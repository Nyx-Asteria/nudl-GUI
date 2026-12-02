// SPDX-License-Identifier: GPL-3.0-only
//! Typed operations for desktop clients. No terminal output parsing.
use std::path::Path;
use anyhow::{Result, ensure};
use cap_std::{ambient_authority, fs::Dir};
use serde::Serialize;
use crate::{cli::Brand, download::{self, Downloader}, verify::{self, Verifier}, prepare_client};

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", content = "bytes", rename_all = "snake_case")]
pub enum Progress {
    DownloadTotal(u64),
    DownloadDelta(u64),
    PostprocessTotal(u64),
    PostprocessDelta(u64),
    VerifyTotal(u64),
    VerifyDelta(u64),
}

pub struct DownloadRequest {
    pub brand: Brand,
    pub region: String,
    pub model_id: String,
    pub name: String,
    pub versions: Vec<String>,
    pub concurrency: usize,
    pub retries: u8,
    pub keep_raw: bool,
}

fn validate_concurrency(n: usize) -> Result<()> {
    ensure!((1..=16).contains(&n), "Concurrency must be between 1 and 16");
    Ok(())
}

/// Re-resolve the selected package against the live catalog before writing.
pub async fn download_firmware(
    request: &DownloadRequest,
    output: &Path,
    emit: impl FnMut(Progress),
) -> Result<()> {
    download_firmware_controlled(request,output,&std::sync::atomic::AtomicBool::new(false),emit).await
}

pub async fn download_firmware_controlled(
    request:&DownloadRequest, output:&Path, stop:&std::sync::atomic::AtomicBool, mut emit:impl FnMut(Progress),
)->Result<()> {
    validate_concurrency(request.concurrency)?;
    ensure!(!request.versions.is_empty(), "No firmware version selected");
    let (client, region, guid) = prepare_client(request.brand, Some(&request.region), false).await?;
    let cars = client.get_cars(&region, &guid, request.brand.as_code_str()).await?;
    let mut matches = cars.into_iter().filter(|car| {
        car.id == request.model_id && car.name == request.name && car.versions == request.versions
    });
    let car = matches.next().ok_or_else(|| anyhow::anyhow!("Selected firmware is no longer available; refresh the catalog"))?;
    ensure!(matches.next().is_none(), "Ambiguous firmware selection; refresh the catalog");
    let firmware = client.get_firmware_info(&region, &car).await?;
    std::fs::create_dir_all(output)?;
    let directory = Dir::open_ambient_dir(output, ambient_authority())?;
    let (worker, mut rx) = Downloader::new(directory, client, car, firmware,
        request.concurrency, request.retries, request.keep_raw);
    let task = worker.download_controlled(stop);
    tokio::pin!(task);
    loop {
        tokio::select! {
            result = &mut task => {
                while let Ok(msg) = rx.try_recv() { emit(download_progress(msg)); }
                return result.map_err(Into::into);
            }
            Some(msg) = rx.recv() => emit(download_progress(msg)),
        }
    }
}

fn download_progress(msg: download::ProgressMessage) -> Progress {
    match msg {
        download::ProgressMessage::TotalDownload(n) => Progress::DownloadTotal(n),
        download::ProgressMessage::Download(n) => Progress::DownloadDelta(n),
        download::ProgressMessage::TotalPostProcess(n) => Progress::PostprocessTotal(n),
        download::ProgressMessage::PostProcess(n) => Progress::PostprocessDelta(n),
    }
}

pub async fn verify_firmware(
    directory: &Path,
    concurrency: usize,
    mut emit: impl FnMut(Progress),
) -> Result<()> {
    validate_concurrency(concurrency)?;
    let directory = Dir::open_ambient_dir(directory, ambient_authority())?;
    let (worker, mut rx) = Verifier::new(directory, concurrency);
    let task = worker.verify();
    tokio::pin!(task);
    loop {
        tokio::select! {
            result = &mut task => {
                while let Ok(msg) = rx.try_recv() { emit(verify_progress(msg)); }
                return result.map_err(Into::into);
            }
            Some(msg) = rx.recv() => emit(verify_progress(msg)),
        }
    }
}

fn verify_progress(msg: verify::ProgressMessage) -> Progress {
    match msg {
        verify::ProgressMessage::Total(n) => Progress::VerifyTotal(n),
        verify::ProgressMessage::Progress(n) => Progress::VerifyDelta(n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn concurrency_limits() {
        for n in [1, 4, 16] { assert!(validate_concurrency(n).is_ok()); }
        for n in [0, 17, usize::MAX] { assert!(validate_concurrency(n).is_err()); }
    }
}
