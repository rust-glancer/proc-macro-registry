#![allow(deprecated)]

#[cfg(test)]
mod tests {
    #[marine_rs_sdk_test::marine_test(config_path = "Config.toml")]
    fn empty_service() {}

    #[marine_rs_sdk_test::fce_test(config_path = "Config.toml")]
    fn legacy_empty_service() {}
}
