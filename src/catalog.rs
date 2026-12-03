// SPDX-License-Identifier: GPL-3.0-only
//! Desktop catalog adapter; preserve upstream vehicle records and variants.
use serde::Serialize;
use crate::{cli::Brand, client::CarInfo, prepare_client};

#[derive(Debug, Serialize)]
pub struct BrandCatalog {
    pub brand: String,
    pub region: Option<String>,
    pub vehicles: Vec<CarInfo>,
    pub error: Option<String>,
}

async fn load_brand(brand: Brand, region: &str) -> BrandCatalog {
    let result = async {
        let (client, resolved, guid) = prepare_client(brand, Some(region), false).await?;
        let vehicles = client.get_cars(&resolved, &guid, brand.as_code_str()).await?;
        Ok::<_, anyhow::Error>((resolved, vehicles))
    }.await;
    let (region, vehicles, error) = match result {
        Ok((r, v)) => (Some(r), v, None),
        Err(e) => (None, Vec::new(), Some(format!("{e:#}"))),
    };
    BrandCatalog { brand: brand.as_pretty_str().to_owned(), region, vehicles, error }
}

/// Resolve region once, then request all brands independently. A failed brand
/// must not hide successful results or silently appear as an empty catalog.
pub async fn load_catalog(region: Option<&str>) -> anyhow::Result<Vec<BrandCatalog>> {
    let region = match region {
        Some(r) => r.to_owned(),
        None => crate::client::NuClientBuilder::new().build()?.get_region().await?,
    };
    let (kia, hyundai, genesis) = tokio::join!(
        load_brand(Brand::Kia, &region),
        load_brand(Brand::Hyundai, &region),
        load_brand(Brand::Genesis, &region),
    );
    Ok(vec![kia, hyundai, genesis])
}

/// Search across marketing names, model names and internal IDs.
pub fn matches_query(car: &CarInfo, query: &str) -> bool {
    let haystack = format!("{} {} {} {}", car.brand.as_code_str(), car.id, car.model, car.name).to_lowercase();
    query.split_whitespace().all(|word| haystack.contains(&word.to_lowercase()))
}

/// Extract explicit four-digit model years from marketing labels only.
/// Unknown or abbreviated ranges are not guessed.
pub fn explicit_years(name: &str) -> Vec<u16> {
    let mut years: Vec<u16> = name.split(|c: char| !c.is_ascii_digit())
        .filter(|s| s.len() == 4)
        .filter_map(|s| s.parse::<u16>().ok())
        .filter(|y| (1990..=2100).contains(y))
        .collect();
    years.sort_unstable();
    years.dedup();
    years
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn year_labels_are_conservative() {
        assert_eq!(explicit_years("2022 K5"), vec![2022]);
        assert_eq!(explicit_years("K5 2021 / 2022"), vec![2021, 2022]);
        assert!(explicit_years("K5 DL322").is_empty());
        assert!(explicit_years("K5 22MY").is_empty());
    }
}
