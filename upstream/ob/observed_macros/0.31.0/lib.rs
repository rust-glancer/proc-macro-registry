use observed::{Enrichment, event};

#[event("http.request")]
#[info("request received")]
pub struct Request {
    #[dimension(metric = "http.method")]
    #[unredacted]
    pub method: &'static str,
}

#[event("timer.tick", disabled)]
#[counter]
pub struct Tick;

#[derive(Enrichment)]
pub struct Context {
    #[dimension(metric)]
    #[unredacted]
    #[if_none(drop)]
    pub worker: Option<u8>,
}
