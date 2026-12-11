use pathgen_core::{ArtifactContract as _, ArtifactEndpoint};
use pathgen_macros::{ArtifactContract, ReceiptContract};

#[derive(ArtifactContract)]
#[artifact(
    schema = "sample.config.v1",
    route = "sample.config",
    kind = "config",
    version = 1,
    canonical(file::toml)
)]
pub struct Config;

#[derive(ReceiptContract)]
#[receipt(
    schema = "sample.receipt.v1",
    route = "sample.receipt",
    kind = "receipt",
    version = 7,
    canonical = file::json,
    exports(file::json, chain::target(route = "chain.sample"))
)]
pub struct Receipt;

pub const ENDPOINTS: (ArtifactEndpoint, ArtifactEndpoint) = (Config::CANONICAL, Receipt::CANONICAL);
