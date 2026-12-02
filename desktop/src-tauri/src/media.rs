// SPDX-License-Identifier: GPL-3.0-only
use serde::{Deserialize,Serialize};

#[derive(Debug,Clone,Deserialize,Serialize,PartialEq,Eq)]
pub struct Drive {
    pub letter:String,
    pub label:String,
    pub filesystem:String,
    pub capacity:u64,
    pub volume_id:String,
    pub disk_id:String,
}

#[cfg(windows)]
fn discover()->Result<Vec<Drive>,String>{
    use std::os::windows::process::CommandExt;
    // Fail closed: only removable volumes on USB/SD/MMC disks, with stable identities.
    let script=r#"$ErrorActionPreference='Stop'
$items=@(Get-Volume | Where-Object { $_.DriveType -eq 'Removable' -and $_.DriveLetter } | ForEach-Object {
 $v=$_
 $p=Get-Partition -DriveLetter $v.DriveLetter
 $d=Get-Disk -Number $p.DiskNumber
 if ($d.BusType -in @('USB','SD','MMC') -and !$d.IsBoot -and !$d.IsSystem -and !$d.IsReadOnly -and !$d.IsOffline -and $d.UniqueId -and $v.UniqueId -and $v.DriveLetter -ne $env:SystemDrive.Substring(0,1)) {
  [pscustomobject]@{letter=[string]$v.DriveLetter;label=[string]$v.FileSystemLabel;filesystem=[string]$v.FileSystem;capacity=[uint64]$v.Size;volume_id=[string]$v.UniqueId;disk_id=[string]$d.UniqueId}
 }
})
ConvertTo-Json -InputObject $items -Compress"#;
    let output=std::process::Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-Command",script]).creation_flags(0x08000000).output().map_err(|e|e.to_string())?;
    if !output.status.success(){return Err("Windows removable-drive discovery failed".into());}
    serde_json::from_slice(&output.stdout).map_err(|e|format!("Invalid drive inventory: {e}"))
}
#[cfg(not(windows))]
fn discover()->Result<Vec<Drive>,String>{Err("Media preparation is supported on Windows only in 1.0.0".into())}

#[tauri::command]
pub async fn media_drives()->Result<Vec<Drive>,String>{
    tauri::async_runtime::spawn_blocking(discover).await.map_err(|e|e.to_string())?
}

// Only recognizable firmware version tokens are inferred. Unknown or mixed
// families must be explicitly confirmed rather than silently guessed.
pub fn filesystem(versions:&[String])->Option<&'static str>{
    let mut selected=None;
    for version in versions {
        let v=version.to_ascii_uppercase();
        let tokens:Vec<_>=v.split('.').collect();
        let fs=if tokens.iter().any(|t|matches!(*t,"S5W"|"S5W_M"|"CCNC"|"CCNC_LITE")){"exFAT"}
        else if tokens.iter().any(|t|matches!(*t,"S5"|"S4")){"FAT32"}
        else{return None};
        if selected.is_some_and(|old|old!=fs){return None}
        selected=Some(fs);
    }
    selected
}
#[tauri::command]
pub fn media_filesystem(package:crate::queue::Package)->Option<&'static str>{filesystem(&package.versions)}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn known_and_unknown_families(){
        assert_eq!(filesystem(&["DL3_22.USA.S5W_M.V016.010.260903".into()]),Some("exFAT"));
        assert_eq!(filesystem(&["DL322.USA.0000.V015.012.260507".into()]),None);
        assert_eq!(filesystem(&["A.S5.B".into(),"B.CCNC.C".into()]),None);
        assert_eq!(filesystem(&[]),None);
    }
}
