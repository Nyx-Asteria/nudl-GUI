// SPDX-License-Identifier: GPL-3.0-only
//! Desktop catalog adapter; preserve upstream vehicle records and variants.
use serde::Serialize;
use crate::{cli::Brand, client::CarInfo, prepare_client};

#[derive(Debug, Serialize)]
pub struct BrandCatalog {
    pub brand: String,
    pub region: Option<String>,
    pub vehicles: Vec<CatalogVehicle>,
    pub error: Option<String>,
}

async fn load_brand(brand: Brand, region: &str) -> BrandCatalog {
    let result = async {
        let (client, resolved, guid) = prepare_client(brand, Some(region), false).await?;
        let vehicles = client.get_cars(&resolved, &guid, brand.as_code_str()).await?;
        Ok::<_, anyhow::Error>((resolved, vehicles))
    }.await;
    let (region, vehicles, error) = match result {
        Ok((r, v)) => (Some(r), v.into_iter().map(CatalogVehicle::from).collect(), None),
        Err(e) => (None, Vec::new(), Some(format!("{e:#}"))),
    };
    BrandCatalog { brand: brand.as_pretty_str().to_owned(), region, vehicles, error }
}

// Countries served by the Middle East navigation update portal.
// These are desktop catalog aliases, not claims of country-specific firmware compatibility.
const EXTRA_EU_COUNTRIES: &[&str] = &["GB", "CH", "MK", "BY", "UA"];

const ME_COUNTRIES: &[&str] = &["SA", "AE", "OM", "QA", "BH", "KW", "JO", "LB", "EG", "MA", "TN", "DZ"];

/// Desktop country selections resolve to shared catalog endpoints.
pub fn catalog_region(selection: &str) -> &str {
    if crate::client::EU_EEA_ISO_3166_1.contains(&selection) || EXTRA_EU_COUNTRIES.contains(&selection) { "EU" }
    else if ME_COUNTRIES.contains(&selection) { "ME" }
    else { selection }
}

/// Resolve region once, then request all brands independently. A failed brand
/// must not hide successful results or silently appear as an empty catalog.
pub async fn load_catalog(region: Option<&str>) -> anyhow::Result<Vec<BrandCatalog>> {
    let region = match region {
        Some(r) => catalog_region(r).to_owned(),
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
/// Expand bounded explicit ranges; unknown years remain unknown.
pub fn explicit_years(name: &str) -> Vec<u16> {
    let mut years: Vec<u16> = name.split(|c: char| !c.is_ascii_digit())
        .filter(|s| s.len() == 4)
        .filter_map(|s| s.parse::<u16>().ok())
        .filter(|y| (1990..=2100).contains(y))
        .collect();
    // Expand explicit bounded ranges, including abbreviated end years.
    let normalized=name.replace(['–','—','~'],"-");
    for (left,right) in normalized.split_once('-').into_iter() {
        let start:String=left.trim_end().chars().rev().take_while(|c|c.is_ascii_digit()).collect::<Vec<_>>().into_iter().rev().collect();
        let end:String=right.trim_start().chars().take_while(|c|c.is_ascii_digit()).collect();
        if start.len()!=4 || !matches!(end.len(),2|4){continue;}
        if let (Ok(a),Ok(mut b))=(start.parse::<u16>(),end.parse::<u16>()){
            if end.len()==2{b=(a/100)*100+b;}
            if (1990..=2100).contains(&a)&&b>=a&&b<=2100&&b-a<=20{years.extend(a..=b);}
        }
    }
    years.sort_unstable();
    years.dedup();
    years
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn country_catalog_mapping_matches_upstream() {
        for country in crate::client::EU_EEA_ISO_3166_1 {
            assert_eq!(catalog_region(country), "EU");
        }
        for country in EXTRA_EU_COUNTRIES {
            assert_eq!(catalog_region(country), "EU");
        }
        for country in ME_COUNTRIES {
            assert_eq!(catalog_region(country), "ME");
        }
        for region in ["IN", "EU", "US", "CA", "AU", "MX", "NZ", "KR", "TR", "RU", "ME"] {
            assert_eq!(catalog_region(region), region);
        }
    }
    #[test]
    fn year_labels_are_conservative() {
        assert_eq!(explicit_years("2022 K5"), vec![2022]);
        assert_eq!(explicit_years("2022-24 K5"), vec![2022,2023,2024]);
        assert_eq!(explicit_years("2025–2026 K5"), vec![2025,2026]);
        assert_eq!(explicit_years("K5 2021 / 2022"), vec![2021, 2022]);
        assert!(explicit_years("K5 DL322").is_empty());
        assert!(explicit_years("K5 22MY").is_empty());
    }
}

#[derive(Debug, Serialize)]
pub struct CatalogVehicle {
    #[serde(flatten)]
    pub car: CarInfo,
    pub catalog_id: String,
    pub vehicle_english: String,
    pub name_english: String,
    pub platform_code: String,
    pub media_type: String,
    pub model_names: Vec<String>,
    pub release_date: Option<String>,
    pub years: Vec<u16>,
}
impl From<CarInfo> for CatalogVehicle {
    fn from(car:CarInfo)->Self {
        let mut years=explicit_years(&car.name);
        if years.is_empty(){years=explicit_years(&car.name_english);}
        Self {catalog_id:car.mcode.clone(),vehicle_english:car.vehicle_english.clone(),
            name_english:car.name_english.clone(),platform_code:car.platform_code.clone(),
            media_type:car.media_type.clone(),model_names:car.model_names.clone(),
            release_date:car.release_date.clone(),years,car}
    }
}
