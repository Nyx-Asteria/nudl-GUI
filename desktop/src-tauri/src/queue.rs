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
pub struct Job { pub id: u64, pub package: Package, pub status: Status }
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
        let job = Job { id: q.next_id, package, status: Status::Queued };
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
