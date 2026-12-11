#[simple_cache_macros::ttl_cache(duration_s = 30, only_some = true)]
pub fn lookup(id: u32) -> Option<u32> {
    Some(id)
}

#[simple_cache_macros::ttl_cache(duration_s = 10, only_ok = true)]
pub async fn lookup_async(id: u32) -> Result<u32, ()> {
    Ok(id)
}
