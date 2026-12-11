use rrw::{Error, RestConfig, RestRequest, StandardRestError};
use rrw_macro::rest;

#[rest]
impl StationClient {
    pub async fn stations(&self) -> Result<Vec<String>, Error<StandardRestError>> {
        RestRequest::<(), ()>::get("/stations")
    }
}

pub fn station_client(config: RestConfig) -> StationClient {
    StationClient::new(config)
}
