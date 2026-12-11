async fn value() -> String {
    String::from("sample")
}

async_static::async_static! {
    pub static ref VALUE: String = value().await;
}

pub async fn read() -> &'static String {
    VALUE.await
}
