use jomini::JominiDeserialize as ReadJomini;

#[derive(ReadJomini)]
pub struct Config {
    #[jomini(alias = "count", duplicated)]
    counters: Vec<u32>,
    #[jomini(default = "default_enabled")]
    enabled: bool,
}

fn default_enabled() -> bool {
    true
}

#[derive(ReadJomini)]
pub struct Borrowed<'a> {
    label: &'a str,
}

#[test]
fn repeated_keys_and_borrowed_values_decode() {
    let config: Config = jomini::text::de::from_utf8_slice(b"count=2 count=4").unwrap();
    assert_eq!(config.counters, vec![2, 4]);
    assert!(config.enabled);
    let borrowed: Borrowed<'_> = jomini::text::de::from_utf8_slice(b"label=sample").unwrap();
    assert_eq!(borrowed.label, "sample");
}

#[derive(ReadJomini)]
pub struct Entry<K, V> {
    pub key: K,
    pub value: V,
}
