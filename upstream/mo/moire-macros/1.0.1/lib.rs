#[moire::instrument]
pub async fn fetch<T>(value: T) -> String
where
    T: ToString,
{
    value.to_string()
}

#[moire::instrument]
pub async fn run() {}

#[moire::instrument]
pub fn make() -> impl std::future::Future<Output = usize> + Send {
    async { 7 }
}
