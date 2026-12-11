#[sync_async::sync_async]
#[derive(Clone)]
pub struct Client<T>
where
    T: Copy,
{
    pub data: T,
    pub enabled: bool,
}

pub fn clients() -> (SyncClient<u32>, AsyncClient<u32>) {
    (
        SyncClient {
            data: 1,
            enabled: true,
        },
        AsyncClient {
            data: 2,
            enabled: true,
        },
    )
}
