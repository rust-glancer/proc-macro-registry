fn nonempty(name: &str) -> bool {
    !name.is_empty()
}

validated_struct::validator! {
    #[derive(serde::Serialize, serde::Deserialize)]
    Config {
        name: String where (nonempty),
        retries: u32,
    }
}

#[cfg(test)]
#[test]
fn setters_return_the_replaced_values() {
    let Ok(mut config) = Config::new("first".into(), 0) else {
        panic!("expected valid config");
    };
    assert_eq!(config.set_retries(2), Ok(0));
    assert_eq!(config.set_name(String::new()), Err(String::new()));
    assert!(Config::validate_name(&"replacement".into()));
}
