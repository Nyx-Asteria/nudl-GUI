// SPDX-License-Identifier: GPL-3.0-only
use std::{sync::Mutex, path::PathBuf, io::Write};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Package {
    pub brand: String,
    pub region: String,
    pub model_id: String,
    pub name: String,
    pub versions: Vec<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Status { Queued, Running, Completed, Failed, Paused }
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Job { #[serde(default)] pub media_type: Option<String>, #[serde(default)] pub root: Option<PathBuf>, pub id: u64, pub package: Package, pub status: Status, pub progress: TransferProgress, pub error: Option<String> }
#[derive(Clone, Default, Deserialize, Serialize)]
struct Inner { next_id: u64, jobs: Vec<Job> }
#[derive(Default)]
pub struct Queue(Mutex<Inner>, Option<PathBuf>, Option<std::fs::File>, std::sync::atomic::AtomicBool, std::sync::Mutex<bool>, std::sync::atomic::AtomicBool);
impl Queue {
    fn add(&self, package: Package, root: PathBuf, media_type:Option<String>) -> Result<Job, String> {
        if package.versions.is_empty() || package.name.is_empty() || package.region.is_empty() || package.model_id.is_empty() {
            return Err("Incomplete firmware selection".into());
        }
        if !matches!(package.brand.as_str(), "Kia" | "Hyundai" | "Genesis") {
            return Err("Unknown brand".into());
        }
        let mut q = self.0.lock().map_err(|_| "Queue unavailable")?;
        if q.jobs.iter().any(|j| j.package == package && matches!(j.status, Status::Queued | Status::Running | Status::Paused)) {
            return Err("Firmware already queued".into());
        }
        let before=q.clone();
        q.next_id = q.next_id.checked_add(1).ok_or("Queue ID exhausted")?;
        let job = Job { media_type, root:Some(root), id: q.next_id, package, status: Status::Queued, progress: TransferProgress::default(), error: None };
        q.jobs.push(job.clone());
        if let Err(e)=self.save(&q){*q=before;return Err(e);}
        Ok(job)
    }
    pub(crate) fn has_queued_work(&self) -> Result<bool, String> {
        Ok(self.list()?.iter().any(|j| matches!(j.status, Status::Queued | Status::Running)))
    }
    fn list(&self) -> Result<Vec<Job>, String> {
        Ok(self.0.lock().map_err(|_| "Queue unavailable")?.jobs.clone())
    }
    fn remove(&self, id: u64) -> Result<(), String> {
        let mut q = self.0.lock().map_err(|_| "Queue unavailable")?;
        let i = q.jobs.iter().position(|j| j.id == id).ok_or("Unknown job")?;
        if q.jobs[i].status == Status::Running { return Err("Cannot remove active download".into()); }
        let before=q.clone();
        q.jobs.remove(i);
        if let Err(e)=self.save(&q){*q=before;return Err(e);}
        Ok(())
    }
}
#[tauri::command]
pub fn enqueue(package: Package, media_type:Option<String>, app:tauri::AppHandle, queue: tauri::State<'_, Queue>) -> Result<Job, String> { let _operation = crate::operations::GATE.work()?; queue.add(package,crate::storage::root(&app),media_type.filter(|s|matches!(s.as_str(),"USB"|"SD"|"DVD"|"USB/DVD"))) }
#[tauri::command]
pub fn queue_list(queue: tauri::State<'_, Queue>) -> Result<Vec<Job>, String> { queue.list() }
#[tauri::command]
pub fn queue_remove(id: u64, queue: tauri::State<'_, Queue>) -> Result<(), String> { let _operation = crate::operations::GATE.work()?; queue.remove(id) }

#[cfg(test)]
mod tests {
    use super::*;
    fn package() -> Package { Package { brand:"Kia".into(),region:"US".into(),model_id:"DL322".into(),name:"2022 K5".into(),versions:vec!["example".into()] } }
    #[test]
    fn duplicate_and_removal() {
        let q=Queue::default();
        let j=q.add(package(),PathBuf::from("test"),None).unwrap();
        assert!(q.add(package(),PathBuf::from("test"),None).is_err());
        q.remove(j.id).unwrap();
        assert!(q.list().unwrap().is_empty());
        assert!(q.add(package(),PathBuf::from("test"),None).unwrap().id > j.id);
    }
}

impl Queue {
    fn claim(&self, id: u64) -> Result<(Package,PathBuf), String> {
        let mut q = self.0.lock().map_err(|_| "Queue unavailable")?;
        if q.jobs.iter().any(|j| j.status == Status::Running) { return Err("Another package is active".into()); }
        let before=q.clone();
        let job = q.jobs.iter_mut().find(|j| j.id == id && matches!(j.status, Status::Queued | Status::Failed | Status::Paused)).ok_or("Job is not queued")?;
        let root=job.root.clone().ok_or("Legacy job has no storage binding; remove and requeue using its original storage location")?;
        job.status = Status::Running;
        job.progress = TransferProgress::default();
        job.error = None;
        let package=job.package.clone();
        if let Err(e)=self.save(&q){*q=before;return Err(e);}
        Ok((package,root))
    }
    fn progress(&self, id: u64, event: nudl::service::Progress) {
        if let Ok(mut q) = self.0.lock() {
            if let Some(job) = q.jobs.iter_mut().find(|j| j.id == id) { job.progress.apply(event); }
        }
    }
    fn finish(&self, id: u64, result: Result<(), String>, paused:bool) -> Result<(), String> {
        if let Ok(mut q) = self.0.lock() {
            if let Some(job) = q.jobs.iter_mut().find(|j| j.id == id) {
                job.status = if paused { Status::Paused } else if result.is_ok() { Status::Completed } else { Status::Failed };
                job.error = if paused {None} else {result.err()};
            }
            self.save(&q)?;
            Ok(())
        } else { Err("Queue unavailable".into()) }
    }
}

#[tauri::command]
pub async fn queue_start(id: u64, app: tauri::AppHandle) -> Result<(), String> {
    let _operation = crate::operations::GATE.work()?;
    use tauri::Manager;
    let queue = app.state::<Queue>();
    let _runner=queue.runner()?;
    let (package,root) = queue.claim(id)?;
    let result = logged_package(&app, &queue, id, package, root).await;
    let paused=matches!(&result,Ok(false));
    let result=result.map(|_|());
    queue.finish(id, result.clone(),paused)?;
    result
}

async fn logged_package(app:&tauri::AppHandle, queue:&Queue, id:u64, package:Package, root:PathBuf)->Result<bool,String>{
    crate::diagnostics::record(app,"Status","download.started");
    let result=run_package(queue,id,package,root).await;
    let (level,event)=match &result {
        Ok(true)=>("Status","download.completed"),
        Ok(false)=>("Warning","download.paused"),
        Err(_)=>("Error","download.failed"),
    };
    crate::diagnostics::record(app,level,event);
    result
}

async fn run_package(queue: &Queue, id: u64, package: Package, root:PathBuf) -> Result<bool, String> {
    use nudl::{cli::Brand, service::{DownloadRequest, download_firmware_controlled}};
    let brand = match package.brand.as_str() {
        "Kia" => Brand::Kia, "Hyundai" => Brand::Hyundai, "Genesis" => Brand::Genesis,
        _ => return Err("Unknown brand".into()),
    };
    // Until multi-version naming is validated, use the first reported version.
    let version = package.versions.first().ok_or("Missing version")?;
    let path = crate::storage::package_path(&root, &package.brand, &package.name, version)?;
    let _ownership = crate::ownership::reserve(&root, &path, &package)?;
    let media=queue.list()?.into_iter().find(|j|j.id==id).and_then(|j|j.media_type);
    if let Some(media)=media {crate::library::save_media(&path,&media)?;}
    crate::library::clear_verified(&path)?;
    crate::library::clear_complete(&path)?;
    let request = DownloadRequest { brand, region:package.region, model_id:package.model_id,
        name:package.name, versions:package.versions, concurrency:4, retries:3, keep_raw:false };
    match download_firmware_controlled(&request, &path, &queue.5, |event| queue.progress(id,event)).await {
        Ok(())=>{},
        Err(e) if queue.5.load(std::sync::atomic::Ordering::Acquire) && e.downcast_ref::<std::io::Error>().is_some_and(|e|e.kind()==std::io::ErrorKind::Interrupted)=>return Ok(false),
        Err(e)=>return Err(format!("{e:#}")),
    }
    crate::library::mark_complete(&path)?;
    Ok(true)
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Counter { pub total: u64, pub done: u64 }
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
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

impl Queue {
    pub fn open(dir: PathBuf) -> Result<Self, String> {
        std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
        let lock=std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(dir.join("queue.lock")).map_err(|e|e.to_string())?;
        fs2::FileExt::try_lock_exclusive(&lock).map_err(|e|format!("Another application instance owns the queue: {e}"))?;
        let path=dir.join("queue.json");
        let mut inner:Inner=match std::fs::read(&path) {
            Ok(data)=>serde_json::from_slice(&data).map_err(|e|format!("Cannot read queue: {e}"))?,
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Inner::default(),
            Err(e)=>return Err(e.to_string()),
        };
        for job in &mut inner.jobs {
            if job.status==Status::Running {
                job.status=Status::Failed;
                job.error=Some("Interrupted by application exit. Retry to resume.".into());
            }
        }
        let queue=Self(Mutex::new(inner),Some(path),Some(lock),std::sync::atomic::AtomicBool::new(false),std::sync::Mutex::new(false),std::sync::atomic::AtomicBool::new(false));
        {let state=queue.0.lock().map_err(|_|"Queue unavailable")?;queue.save(&state)?;}
        Ok(queue)
    }
    fn save(&self, state:&Inner)->Result<(),String>{
        let Some(path)=&self.1 else{return Ok(())};
        let parent=path.parent().ok_or("Missing queue parent")?;
        let mut tmp=tempfile::NamedTempFile::new_in(parent).map_err(|e|e.to_string())?;
        let data=serde_json::to_vec(state).map_err(|e|e.to_string())?;
        tmp.write_all(&data).and_then(|_|tmp.as_file().sync_all()).map_err(|e|e.to_string())?;
        tmp.persist(path).map_err(|e|e.to_string())?;
        Ok(())
    }
}

struct Runner<'a>(&'a Queue);
impl Drop for Runner<'_>{
    fn drop(&mut self){if let Ok(mut stop)=self.0.4.lock(){*stop=false;self.0.5.store(false,std::sync::atomic::Ordering::Release);self.0.3.store(false,std::sync::atomic::Ordering::Release);}}
}
impl Queue {
    fn runner(&self)->Result<Runner<'_>,String>{
        let mut stop=self.4.lock().map_err(|_|"Queue control unavailable")?;
        self.3.compare_exchange(false,true,std::sync::atomic::Ordering::AcqRel,std::sync::atomic::Ordering::Acquire).map_err(|_|"Queue already running")?;
        *stop=false;
        self.5.store(false,std::sync::atomic::Ordering::Release);
        Ok(Runner(self))
    }
}
#[tauri::command]
pub fn queue_active(queue:tauri::State<'_,Queue>)->bool{
    queue.3.load(std::sync::atomic::Ordering::Acquire)
}
#[tauri::command]
pub async fn queue_run(app:tauri::AppHandle)->Result<(),String>{
    let _operation = crate::operations::GATE.work()?;
    use tauri::Manager;
    let queue=app.state::<Queue>();
    let _runner=queue.runner()?;
    // Snapshot the eligible IDs: new arrivals wait for the next explicit run.
    let ids:Vec<_>=queue.list()?.into_iter().filter(|j|j.status==Status::Queued&&j.root.is_some()).map(|j|j.id).collect();
    for id in ids {
        let claim={
            let stop=queue.4.lock().map_err(|_|"Queue control unavailable")?;
            if *stop {break;}
            queue.claim(id)
        };
        let (package,root)=match claim{
            Ok(v)=>v,
            Err(e)=>{
                if !queue.list()?.iter().any(|j|j.id==id){continue;}
                return Err(e);
            }
        };
        let result=logged_package(&app,&queue,id,package,root).await;
        let paused=matches!(&result,Ok(false));
        queue.finish(id,result.map(|_|()),paused)?;
    }
    Ok(())
}
#[cfg(test)]
mod runner_tests{
    use super::*;
    #[test]
    fn exclusive_runner_releases_on_drop(){
        let q=Queue::default();
        let guard=q.runner().unwrap();
        assert!(q.runner().is_err());
        drop(guard);
        assert!(q.runner().is_ok());
    }
}

#[tauri::command]
pub fn queue_stop_after_current(queue:tauri::State<'_,Queue>)->Result<(),String>{
    let mut stop=queue.4.lock().map_err(|_|"Queue control unavailable")?;
    if queue.3.load(std::sync::atomic::Ordering::Acquire){*stop=true;}
    Ok(())
}
#[tauri::command]
pub fn queue_stop_pending(queue:tauri::State<'_,Queue>)->Result<bool,String>{
    Ok(*queue.4.lock().map_err(|_|"Queue control unavailable")?)
}

#[tauri::command]
pub fn queue_pause(queue:tauri::State<'_,Queue>)->Result<(),String>{
    let mut stop=queue.4.lock().map_err(|_|"Queue control unavailable")?;
    if queue.3.load(std::sync::atomic::Ordering::Acquire){
        *stop=true;
        queue.5.store(true,std::sync::atomic::Ordering::Release);
    }
    Ok(())
}
#[tauri::command]
pub fn queue_pause_pending(queue:tauri::State<'_,Queue>)->bool{
    queue.5.load(std::sync::atomic::Ordering::Acquire)
}
