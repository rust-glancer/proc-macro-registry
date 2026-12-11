use split_async::split;

fn get_sync() -> u32 {
    42
}

async fn get_async() -> u32 {
    42
}

#[split]
pub async fn value() -> u32 {
    choose!(get_sync, get_async)().await
}

pub fn use_sync() -> u32 {
    sync_value()
}

mod api {
    pub fn sync_load() -> u32 {
        7
    }

    pub async fn async_load() -> u32 {
        8
    }
}

#[split]
pub async fn fetch() -> u32 {
    choose!(api::load)().await
}

pub fn fetch_sync() -> u32 {
    sync_fetch()
}
