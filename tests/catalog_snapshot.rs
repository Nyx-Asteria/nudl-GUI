use nudl::catalog::explicit_years;
#[test]
fn us_k5_catalog_years() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("fixtures/k5-us.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let expected: Vec<u16> = serde_json::from_value(row["years"].clone()).unwrap();
        assert_eq!(explicit_years(row["name"].as_str().unwrap()), expected);
    }
    assert_eq!(rows[2]["versions"].as_array().unwrap().len(), 4);
}
