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
    pub partition_offset:u64,
}

#[cfg(windows)]
pub(crate) fn discover()->Result<Vec<Drive>,String>{
    use std::os::windows::process::CommandExt;
    // Fail closed: only removable volumes on USB/SD/MMC disks, with stable identities.
    let script=r#"$ErrorActionPreference='Stop'
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$items=@(Get-Volume | Where-Object { $_.DriveType -eq 'Removable' -and $_.DriveLetter } | ForEach-Object {
 $v=$_
 $p=Get-Partition -DriveLetter $v.DriveLetter
 $d=Get-Disk -Number $p.DiskNumber
 if (!$p.IsBoot -and !$p.IsSystem -and $d.BusType -in @('USB','SD','MMC') -and !$d.IsBoot -and !$d.IsSystem -and !$d.IsReadOnly -and !$d.IsOffline -and $d.UniqueId -and $v.UniqueId -and $v.DriveLetter -ne $env:SystemDrive.Substring(0,1)) {
  [pscustomobject]@{letter=[string]$v.DriveLetter;label=[string]$v.FileSystemLabel;filesystem=[string]$v.FileSystem;capacity=[uint64]$v.Size;volume_id=[string]$v.UniqueId;disk_id=[string]$d.UniqueId;partition_offset=[uint64]$p.Offset}
 }
})
ConvertTo-Json -InputObject $items -Compress"#;
    let output=std::process::Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-Command",script]).creation_flags(0x08000000).output().map_err(|e|e.to_string())?;
    if !output.status.success(){return Err("Windows removable-drive discovery failed".into());}
    serde_json::from_slice(&output.stdout).map_err(|e|format!("Invalid drive inventory: {e}"))
}
#[cfg(not(windows))]
pub(crate) fn discover()->Result<Vec<Drive>,String>{Err("Media preparation is supported on Windows only in 1.0.0".into())}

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

pub fn validate_capacity(drive:&Drive,fs:&str,files:&[(std::path::PathBuf,u64)])->Result<(),String>{
    if !matches!(fs,"FAT32"|"exFAT"){return Err("Unsupported filesystem".into());}
    if fs=="FAT32" && files.iter().any(|(_,size)|*size>u32::MAX as u64){return Err("Firmware contains a file too large for FAT32".into());}
    let total=files.iter().try_fold(0u64,|sum,(_,size)|sum.checked_add(*size)).ok_or("Firmware size overflow")?;
    // Conservative allowance for allocation and filesystem overhead.
    let required=total.checked_add((total/100).max(64*1024*1024)).ok_or("Firmware size overflow")?;
    if drive.capacity<required{return Err("Insufficient media capacity including filesystem overhead".into());}
    Ok(())
}

#[cfg(windows)]
pub fn format_confirmed(drive:&Drive,fs:&str)->Result<(),String>{
    use std::os::windows::process::CommandExt;
    if !matches!(fs,"FAT32"|"exFAT"){return Err("Unsupported filesystem".into());}
    if drive.letter.len()!=1 || !drive.letter.as_bytes()[0].is_ascii_uppercase() || drive.disk_id.is_empty() || drive.volume_id.is_empty(){return Err("Invalid drive identity".into());}
    if !discover()?.iter().any(|d|d==drive){return Err("Selected drive changed; refresh and confirm again".into());}
    // Values are passed as environment variables, never interpolated into code.
    // Format the resolved volume object, not a drive-letter string.
    let script=r#"$ErrorActionPreference='Stop'
$principal=[Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
if (!$principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {throw 'Formatting requires administrator permissions. Close NUDL GUI, run it as administrator, and confirm the drive again.'}
$v=Get-Volume -DriveLetter $env:NUDL_LETTER
$p=Get-Partition -DriveLetter $env:NUDL_LETTER
$d=Get-Disk -Number $p.DiskNumber
if ([string]$p.Offset -ne $env:NUDL_OFFSET -or $v.UniqueId -cne $env:NUDL_VOLUME -or $d.UniqueId -cne $env:NUDL_DISK -or [string]$v.Size -ne $env:NUDL_SIZE -or $v.DriveType -ne 'Removable' -or $d.BusType -notin @('USB','SD','MMC') -or $d.IsBoot -or $d.IsSystem -or $d.IsReadOnly -or $d.IsOffline -or $p.IsBoot -or $p.IsSystem -or $v.DriveLetter -eq $env:SystemDrive.Substring(0,1)) {throw 'Drive identity or safety check failed'}
$v | Format-Volume -FileSystem $env:NUDL_FS -NewFileSystemLabel 'NUDL' -Confirm:$false -ErrorAction Stop | Out-Null
"#;
    let output=std::process::Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-Command",script]).env("NUDL_LETTER",&drive.letter).env("NUDL_VOLUME",&drive.volume_id).env("NUDL_DISK",&drive.disk_id).env("NUDL_SIZE",drive.capacity.to_string()).env("NUDL_OFFSET",drive.partition_offset.to_string()).env("NUDL_FS",fs).creation_flags(0x08000000).output().map_err(|e|e.to_string())?;
    if !output.status.success(){return Err(format!("Formatting failed (administrator permissions or Windows filesystem limits may apply): {}",String::from_utf8_lossy(&output.stderr)));}
    Ok(())
}
#[cfg(not(windows))]
pub fn format_confirmed(_: &Drive,_:&str)->Result<(),String>{Err("Windows only".into())}

#[cfg(test)]
mod capacity_tests{
    use super::*;
    #[test]fn rejects_oversize_fat32_file_and_small_media(){
        let mut d=Drive{letter:"G".into(),label:String::new(),filesystem:String::new(),capacity:64_000_000_000,volume_id:"v".into(),disk_id:"d".into(),partition_offset:1048576};
        let files=vec![("firmware.bin".into(),u32::MAX as u64+1)];
        assert!(validate_capacity(&d,"FAT32",&files).is_err());
        assert!(validate_capacity(&d,"exFAT",&files).is_ok());
        d.capacity=100;
        assert!(validate_capacity(&d,"exFAT",&files).is_err());
        assert!(validate_capacity(&d,"NTFS",&files).is_err());
    }
}
