pub const COLOR: &str = dotenvy_macro::dotenv!("WITNESS_DOTENVY_COLOR");

pub const COLOR_WITH_ERROR: &str =
    dotenvy_macro::dotenv!("WITNESS_DOTENVY_COLOR", "Missing color fixture");
