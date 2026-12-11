mii_http_client::client! {
    pub struct StatusApi;
    spec = "status.http";
    GET /status as status => String;
}

pub fn status_api(base: &str) -> mii_http_client::Result<StatusApi> {
    StatusApi::new(base)
}
