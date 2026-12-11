pub trait Handler {
    fn read(value: u8) -> impl std::future::Future<Output = Result<u8, reqwest::Error>> + Send;
}

pub struct Service;

#[cruxmont::http_tx::http_transaction(Service, Handler)]
async fn read(value: u8) -> u8 {
    Ok(value)
}
