// SPDX-License-Identifier: GPL-3.0-only
use std::{fs,io::{Read,Write},path::{Path,PathBuf}};
use serde::Serialize;
use crate::queue::Package;
#[derive(Clone,Serialize)]
pub struct CopyProgress { pub done:u64,pub total:u64 }
fn inventory(root:&Path,dir:&Path,out:&mut Vec<(PathBuf,u64)>)->Result<(),String>{
    for e in fs::read_dir(dir).map_err(|e|e.to_string())? {
        let e=e.map_err(|e|e.to_string())?;
        let t=e.file_type().map_err(|e|e.to_string())?;
        if t.is_dir(){inventory(root,&e.path(),out)?;}
        else if t.is_file(){out.push((e.path().strip_prefix(root).map_err(|e|e.to_string())?.to_owned(),e.metadata().map_err(|e|e.to_string())?.len()));}
        else{return Err("Unsupported file type in firmware".into());}
    }
    Ok(())
}
fn check_destination(dest:&Path)->Result<(),String>{
    for entry in fs::read_dir(dest).map_err(|e|e.to_string())? {
        let entry=entry.map_err(|e|e.to_string())?;
        let kind=entry.file_type().map_err(|e|e.to_string())?;
        let name=entry.file_name();
        let allowed=kind.is_dir() && !kind.is_symlink() &&
            (name.eq_ignore_ascii_case("System Volume Information") || name.eq_ignore_ascii_case("$RECYCLE.BIN"));
        if !allowed {return Err("Destination must be empty except for recognized Windows system folders; no files will be overwritten".into());}
    }
    Ok(())
}
fn copy_empty(source:&Path,dest:&Path,progress:impl Fn(CopyProgress))->Result<(),String>{
    check_destination(dest)?;
    let mut files=Vec::new();inventory(source,source,&mut files)?;
    let total=files.iter().try_fold(0u64,|a,(_,n)|a.checked_add(*n)).ok_or("Size overflow")?;
    if fs2::available_space(dest).map_err(|e|e.to_string())?<total{return Err("Insufficient destination space".into());}
    let mut done=0;let mut buf=vec![0u8;1024*1024];progress(CopyProgress{done,total});
    let mut last_report=std::time::Instant::now();
    for (relative,_) in files {
        let first=relative.components().next().ok_or("Empty firmware path")?.as_os_str();
        if first.eq_ignore_ascii_case("System Volume Information")||first.eq_ignore_ascii_case("$RECYCLE.BIN"){return Err("Firmware conflicts with reserved Windows directory".into());}
        let target=dest.join(&relative);
        fs::create_dir_all(target.parent().ok_or("Missing parent")?).map_err(|e|e.to_string())?;
        let mut input=fs::File::open(source.join(relative)).map_err(|e|e.to_string())?;
        let mut output=fs::OpenOptions::new().write(true).create_new(true).open(target).map_err(|e|e.to_string())?;
        loop{let n=input.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break}output.write_all(&buf[..n]).map_err(|e|e.to_string())?;done+=n as u64;if last_report.elapsed()>=std::time::Duration::from_millis(250){progress(CopyProgress{done,total});last_report=std::time::Instant::now();}}
        output.sync_all().map_err(|e|e.to_string())?;
    }
    progress(CopyProgress{done,total});
    Ok(())
}
#[cfg(test)]
mod destination_tests {
    use super::*;
    #[test]
    fn windows_metadata_allowed_but_user_content_rejected(){
        let dir=tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("System Volume Information")).unwrap();
        fs::create_dir(dir.path().join("$RECYCLE.BIN")).unwrap();
        assert!(check_destination(dir.path()).is_ok());
        fs::write(dir.path().join("existing.bin"),b"keep").unwrap();
        assert!(check_destination(dir.path()).is_err());
        assert_eq!(fs::read(dir.path().join("existing.bin")).unwrap(),b"keep");
    }
}

#[derive(Clone,Serialize)]
pub struct PreparationProgress { pub phase:&'static str,pub done:u64,pub total:u64 }

// Convert the verifier's delta events into phase-local cumulative byte progress.
#[derive(Default)]
struct VerifyProgress { done:u64,total:u64 }
impl VerifyProgress {
    fn apply(&mut self,event:nudl::service::Progress) {
        match event {
            nudl::service::Progress::VerifyTotal(n)=>self.total=n,
            nudl::service::Progress::VerifyDelta(n)=>self.done=self.done.saturating_add(n),
            _=>{},
        }
    }
}

async fn verify_with_progress(path:&Path,phase:&'static str,progress:&tauri::ipc::Channel<PreparationProgress>)->Result<(),String>{
    let mut counts=VerifyProgress::default();
    let mut last=std::time::Instant::now();
    let result=nudl::service::verify_firmware(path,4,|event|{
        let is_total=matches!(&event,nudl::service::Progress::VerifyTotal(_));
        counts.apply(event);
        if is_total||last.elapsed()>=std::time::Duration::from_millis(250){
            let _=progress.send(PreparationProgress{phase,done:counts.done,total:counts.total});
            last=std::time::Instant::now();
        }
    }).await;
    let _=progress.send(PreparationProgress{phase,done:counts.done,total:counts.total});
    result.map_err(|e|format!("{e:#}"))
}

#[cfg(test)]
mod verify_progress_tests {
    use super::*;
    use nudl::service::Progress::*;
    #[test]
    fn accumulates_deltas_and_keeps_phases_independent(){
        let mut source=VerifyProgress::default();
        source.apply(VerifyTotal(100));
        source.apply(VerifyDelta(30));
        source.apply(DownloadDelta(90));
        source.apply(VerifyDelta(70));
        assert_eq!((source.done,source.total),(100,100));
        let mut destination=VerifyProgress::default();
        destination.apply(VerifyDelta(5));
        destination.apply(VerifyTotal(80));
        assert_eq!((destination.done,destination.total),(5,80));
    }
}

static PREPARING:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
pub fn preparation_active()->bool { PREPARING.load(std::sync::atomic::Ordering::Acquire) }
struct PreparationGuard;
impl Drop for PreparationGuard{
    fn drop(&mut self){PREPARING.store(false,std::sync::atomic::Ordering::Release);}
}

#[tauri::command]
pub async fn media_prepare(app:tauri::AppHandle,package:Package,drive:crate::media::Drive,filesystem:String,confirmation:String,progress:tauri::ipc::Channel<PreparationProgress>)->Result<(),String>{
    crate::diagnostics::record(&app,"Status","media.started");
    let result:Result<(),String>=async {
        let _operation = crate::operations::GATE.work()?;
        use std::sync::atomic::Ordering;
        if confirmation!=format!("ERASE {}:",drive.letter){return Err("Explicit drive confirmation required".into());}
        PREPARING.compare_exchange(false,true,Ordering::AcqRel,Ordering::Acquire).map_err(|_|"Another media preparation is active")?;
        let _guard=PreparationGuard;
        if let Some(expected)=crate::media::filesystem(&package.versions){
            if filesystem!=expected{return Err(format!("This firmware requires {expected}"));}
        }
        let root=crate::storage::root(&app);
        let entry=crate::library::scan(&root)?.into_iter().find(|e|e.package==package&&e.complete).ok_or("Completed firmware required")?;
        let _lock=crate::ownership::reserve(&root,&entry.path,&package)?;
        if !crate::library::scan(&root)?.iter().any(|e|e.path==entry.path&&e.package==package&&e.complete){return Err("Firmware is no longer complete".into());}
        if matches!(entry.media_type.as_deref(),Some("DVD")){return Err("Optical media unsupported".into());}
        if drive.letter.len()!=1 || !drive.letter.as_bytes()[0].is_ascii_uppercase(){return Err("Invalid drive letter".into());}
        let dest=PathBuf::from(format!("{}:\\",drive.letter));
        let canonical=dest.canonicalize().map_err(|e|e.to_string())?;
        let root=root.canonicalize().map_err(|e|e.to_string())?;
        if canonical.starts_with(&root)||root.starts_with(&canonical){return Err("Destination overlaps managed storage".into());}
        // Also protect application data and executable locations.
        use tauri::Manager;
        for path in [app.path().app_data_dir().map_err(|e|e.to_string())?,std::env::current_exe().map_err(|e|e.to_string())?]{
            if path.canonicalize().map_err(|e|e.to_string())?.starts_with(&canonical){return Err("Destination contains application files".into());}
        }
        let mut files=Vec::new();inventory(&entry.path,&entry.path,&mut files)?;
        for (relative,_) in &files {
            let first=relative.components().next().ok_or("Empty firmware path")?.as_os_str();
            if first.eq_ignore_ascii_case("System Volume Information")||first.eq_ignore_ascii_case("$RECYCLE.BIN"){return Err("Firmware conflicts with reserved Windows directory".into());}
        }
        crate::media::validate_capacity(&drive,&filesystem,&files)?;
        let selected=drive.clone();
        if !tauri::async_runtime::spawn_blocking(move||crate::media::discover().map(|ds|ds.contains(&selected))).await.map_err(|e|e.to_string())??{return Err("Drive changed; refresh and confirm again".into());}
        let report=|phase,done,total|{let _=progress.send(PreparationProgress{phase,done,total});};
        crate::diagnostics::record(&app,"Status","media.verifying_source");
        report("verifying_source",0,0);
        crate::library::clear_verified(&entry.path)?;
        verify_with_progress(&entry.path,"verifying_source",&progress).await.map_err(|e|format!("Source verification failed; drive not formatted: {e:#}"))?;
        crate::library::mark_verified(&entry.path)?;
        crate::diagnostics::record(&app,"Status","media.formatting");
        report("formatting",0,0);
        let source=entry.path;
        let channel=progress.clone();
        let log_app=app.clone();
        let prepared_root=tauri::async_runtime::spawn_blocking(move||{
            crate::media::format_confirmed(&drive,&filesystem)?;
            // A format may change volume identity; require the same physical disk
            // and drive letter, and the requested filesystem before writing.
            let current=crate::media::discover()?.into_iter().find(|d|d.letter==drive.letter&&d.disk_id==drive.disk_id&&d.partition_offset==drive.partition_offset&&d.filesystem.eq_ignore_ascii_case(&filesystem)).ok_or("Formatted drive could not be reidentified; no firmware copied")?;
            if current.capacity.abs_diff(drive.capacity)>64*1024*1024{return Err("Formatted volume capacity changed unexpectedly".into());}
            let target=PathBuf::from(format!("{}:\\",current.letter)).canonicalize().map_err(|e|e.to_string())?;
            crate::diagnostics::record(&log_app,"Status","media.copying");
            copy_empty(&source,&target,|p|{let _=channel.send(PreparationProgress{phase:"copying",done:p.done,total:p.total});}).map_err(|e|format!("Copy failed; formatted media may contain partial files: {e}"))?;
            Ok::<PathBuf,String>(target)
        }).await.map_err(|e|e.to_string())??;
        crate::diagnostics::record(&app,"Status","media.verifying_destination");
        report("verifying_destination",0,0);
        verify_with_progress(&prepared_root,"verifying_destination",&progress).await.map_err(|e|format!("Destination verification failed: {e:#}"))?;
        report("complete",1,1);
        Ok(())
    }.await;
    match &result {
        Ok(())=>crate::diagnostics::record(&app,"Status","media.completed"),
        Err(_)=>crate::diagnostics::record(&app,"Error","media.failed"),
    }
    result
}
