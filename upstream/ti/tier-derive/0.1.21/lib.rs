#[derive(serde::Deserialize, tier::TierConfig)]
pub struct Config {
    #[serde(rename = "url", alias = "endpoint")]
    #[tier(env = "SERVICE_URL", non_empty)]
    pub address: String,
    #[tier(secret, deny_sources("env", "cli"))]
    pub token: String,
}

#[derive(tier::TierPatch)]
pub struct ConfigPatch {
    #[tier(path_expr = Config::PATH_ADDRESS)]
    pub endpoint: Option<String>,
    #[tier(nested, path = "db")]
    pub database: Option<DatabasePatch>,
}

#[derive(tier::TierPatch)]
pub struct DatabasePatch {
    pub host: Option<String>,
}
