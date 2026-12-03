// SPDX-FileCopyrightText: 2024-2026 Andrew Gunnerson
// SPDX-License-Identifier: GPL-3.0-only

pub mod cancel;
pub mod catalog;
pub mod cli;
pub mod client;
mod constants;
mod crypto;
pub mod download;
pub mod model;
pub mod progress;
pub mod service;
pub mod verify;
pub mod version;

use std::fmt;
use anyhow::{Context, Result};
use crate::{cli::Brand, client::{CarInfo, NuClient, NuClientBuilder}};

pub async fn prepare_client(
    brand: Brand,
    region: Option<&str>,
    ignore_tls_validation: bool,
) -> Result<(NuClient, String, String)> {
    let client = NuClientBuilder::new()
        .ignore_tls_validation(ignore_tls_validation)
        .build()?;

    let (autodetected, region) = match region {
        Some(r) => (false, r.to_owned()),
        None => (true, client.get_region().await?),
    };

    if let Err(e) = client.validate_region(brand.as_code_str(), &region).await {
        return if autodetected {
            Err(e).context("Could not autodetect the region. Please manually specify a region.")
        } else {
            Err(e.into())
        };
    }

    let guid = client.get_guid(&region).await?;

    Ok((client, region, guid))
}


#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selector {
    Model(String),
    Name(String),
    Version(String),
}

impl Selector {
    pub fn all_for_car(car: &CarInfo) -> Vec<Self> {
        let mut result = vec![Self::Model(car.id.clone()), Self::Name(car.name.clone())];

        result.extend(car.versions.iter().cloned().map(Self::Version));

        result
    }

    pub fn matches_car(&self, car: &CarInfo) -> bool {
        match self {
            Self::Model(m) => car.id == *m,
            Self::Name(n) => car.name == *n,
            Self::Version(v) => car.versions.contains(v),
        }
    }
}

impl fmt::Display for Selector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Model(m) => write!(f, "-m {m}"),
            Self::Name(n) => write!(f, "-n \"{n}\""),
            Self::Version(v) => write!(f, "-v {v}"),
        }
    }
}

