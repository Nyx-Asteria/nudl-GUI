// SPDX-License-Identifier: GPL-3.0-only
use std::sync::Mutex;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Package {
    pub brand: String,
    pub region: String,
    pub model_id: String,
    pub name: String,
    pub versions: Vec<String>,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Status { Queued, Running, Completed, Failed }
#[derive(Clone, Debug, Serialize)]
pub struct Job { pub id: u64, pub package: Package, pub status: Status, pub progress: TransferProgress, pub error: Option<String> }
#[derive(Default)]
struct Inner { next_id: u64, jobs: Vec<Job> }
#[derive(Default)]
pub struct Queue(Mutex<Inner>);
impl Queue {
    fn add(&self, package: Package) -> Result<Job, String> {
        if package.versions.is_empty() || package.name.is_empty() || package.region.is_empty() || package.model_id.is_empty() {
            return Err("Incomplete firmware selection".into());
        }
        if !matches!(package.brand.as_str(), "Kia" | "Hyundai" | "Genesis") {
            return Err("Unknown brand".into());
        }
        let mut q = self.0.lock().map_err(|_| "Queue unavailable")?;
        if q.jobs.iter().any(|j| j.package == package && matches!(j.status, Status::Queued | Status::Running)) {
            return Err("Firmware already queued".into());
        }
        q.next_id = q.next_id.checked_add(1).ok_or("Queue ID exhausted")?;
        let job = Job { id: q.next_id, package, status: Status::Queued, progress: TransferProgress::default(), error: None };
        q.jobs.push(job.clone());
        Ok(job)
    }
    fn list(&self) -> Result<Vec<Job>, String> {
        Ok(self.0.lock().map_err(|_| "Queue unavailable")?.jobs.clone())
    }
    fn remove(&self, id: u64) -> Result<(), String> {
        let mut q = self.0.lock().map_err(|_| "Queue unavailable")?;
        let i = q.jobs.iter().position(|j| j.id == id).ok_or("Unknown job")?;
        if q.jobs[i].status == Status::Running { return Err("Cannot remove active download".into()); }
        q.jobs.remove(i);
        Ok(())
    }
}
#[tauri::command]
pub fn enqueue(package: Package, queue: tauri::State<'_, Queue>) -> Result<Job, String> { queue.add(package) }
#[tauri::command]
pub fn queue_list(queue: tauri::State<'_, Queue>) -> Result<Vec<Job>, String> { queue.list() }
#[tauri::command]
pub fn queue_remove(id: u64, queue: tauri::State<'_, Queue>) -> Result<(), String> { queue.remove(id) }

#[cfg(test)]
mod tests {
    use super::*;
    fn package() -> Package { Package { brand:"Kia".into(),region:"US".into(),model_id:"DL322".into(),name:"2022 K5".into(),versions:vec!["example".into()] } }
    #[test]
    fn duplicate_and_removal() {
        let q=Queue::default();
        let j=q.add(package()).unwrap();
        assert!(q.add(package()).is_err());
        q.remove(j.id).unwrap();
        assert!(q.list().unwrap().is_empty());
        assert!(q.add(package()).unwrap().id > j.id);
    }
}

impl Queue {
    fn claim(&self, id: u64) -> Result<Package, String> {
        let mut q = self.0.lock().map_err(|_| "Queue unavailable")?;
        if q.jobs.iter().any(|j| j.status == Status::Running) { return Err("Another package is active".into()); }
        let job = q.jobs.iter_mut().find(|j| j.id == id && j.status == Status::Queued).ok_or("Job is not queued")?;
        job.status = Status::Running;
        Ok(job.package.clone())
    }
    fn progress(&self, id: u64, event: nudl::service::Progress) {
        if let Ok(mut q) = self.0.lock() {
            if let Some(job) = q.jobs.iter_mut().find(|j| j.id == id) { job.progress.apply(event); }
        }
    }
    fn finish(&self, id: u64, result: Result<(), String>) {
        if let Ok(mut q) = self.0.lock() {
            if let Some(job) = q.jobs.iter_mut().find(|j| j.id == id) {
                job.status = if result.is_ok() { Status::Completed } else { Status::Failed };
                job.error = result.err();
            }
        }
    }
}

#[tauri::command]
pub async fn queue_start(id: u64, app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    let queue = app.state::<Queue>();
    let package = queue.claim(id)?;
    let result = run_package(&app, &queue, id, package).await;
    queue.finish(id, result.clone());
    result
}

async fn run_package(app: &tauri::AppHandle, queue: &Queue, id: u64, package: Package) -> Result<(), String> {
    use nudl::{cli::Brand, service::{DownloadRequest, download_firmware, verify_firmware}};
    use tauri::Manager;
    let brand = match package.brand.as_str() {
        "Kia" => Brand::Kia, "Hyundai" => Brand::Hyundai, "Genesis" => Brand::Genesis,
        _ => return Err("Unknown brand".into()),
    };
    let root = app.path().document_dir().map_err(|e| e.to_string())?.join("NUDL-GUI");
    // Until multi-version naming is validated, use the first reported version.
    let version = package.versions.first().ok_or("Missing version")?;
    let path = crate::storage::package_path(&root, &package.brand, &package.name, version)?;
    // Initial transfer implementation never adopts an existing directory.
    // Resume and ownership metadata are a separate release gate.
    let parent = path.parent().ok_or("Missing parent")?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let canonical_root = root.canonicalize().map_err(|e| e.to_string())?;
    let canonical_parent = parent.canonicalize().map_err(|e| e.to_string())?;
    if !canonical_parent.starts_with(&canonical_root) { return Err("Destination escapes storage root".into()); }
    std::fs::create_dir(&path).map_err(|e| format!("Cannot reserve new package directory: {e}"))?;
    let request = DownloadRequest { brand, region:package.region, model_id:package.model_id,
        name:package.name, versions:package.versions, concurrency:4, retries:3, keep_raw:false };
    download_firmware(&request, &path, |event| queue.progress(id,event)).await.map_err(|e| format!("{e:#}"))?;
    verify_firmware(&path, 4, |event| queue.progress(id,event)).await.map_err(|e| format!("{e:#}"))?;
    Ok(())
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Counter { pub total: u64, pub done: u64 }
#[derive(Clone, Debug, Default, Serialize)]
pub struct TransferProgress {
    pub download: Counter,
    pub postprocess: Counter,
    pub verify: Counter,
    pub verifying: bool,
}
impl TransferProgress {
    fn apply(&mut self, event: nudl::service::Progress) {
        use nudl::service::Progress::*;
        match event {
            DownloadTotal(n) => self.download.total=n,
            PostprocessTotal(n) => self.postprocess.total=n,
            VerifyTotal(n) => { self.verifying=true; self.verify.total=n; },
            DownloadDelta(n) => self.download.done=self.download.done.saturating_add(n),
            PostprocessDelta(n) => self.postprocess.done=self.postprocess.done.saturating_add(n),
            VerifyDelta(n) => { self.verifying=true; self.verify.done=self.verify.done.saturating_add(n); },
        }
    }
}
#[cfg(test)]
mod progress_tests {
    use super::*;
    #[test]
    fn interleaved_events_preserve_totals_and_resume_bytes() {
        use nudl::service::Progress::*;
        let mut p=TransferProgress::default();
        for e in [DownloadTotal(100),PostprocessTotal(200),DownloadDelta(40),PostprocessDelta(20),DownloadDelta(10),PostprocessDelta(30)] {p.apply(e);}
        assert_eq!((p.download.total,p.download.done),(100,50));
        assert_eq!((p.postprocess.total,p.postprocess.done),(200,50));
        p.apply(VerifyTotal(200));p.apply(VerifyDelta(10));
        assert!(p.verifying);assert_eq!(p.verify.done,10);
    }
}
