#[derive(premortem::DeriveValidate)]
#[validate(custom = "check_config")]
pub struct Config {
    #[validate(non_empty)]
    pub host: String,
    #[validate(range(1..=65535))]
    pub port: u16,
    #[sensitive]
    #[validate(min_length(8), message = "Expected an access token")]
    pub token: String,
    #[validate(nested)]
    pub extra: Option<Extra>,
}

#[derive(premortem::DeriveValidate)]
pub struct Extra {
    #[validate(positive)]
    pub retries: u32,
}

fn check_config(_: &Config) -> premortem::ConfigValidation<()> {
    stillwater::Validation::Success(())
}
