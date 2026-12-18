pub trait Handler {
    fn read(value: u8) -> impl std::future::Future<Output = Result<u8, sqlx::Error>> + Send;
}

pub struct Service;

#[cruxmont::db_tx::db_transaction(Service, Handler)]
async fn read(value: u8) -> u8 {
    Ok(value)
}
