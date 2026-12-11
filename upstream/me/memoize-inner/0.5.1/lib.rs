pub const RETENTION: std::time::Duration = std::time::Duration::from_secs(15);

#[memoize::memoize(SharedCache, Capacity: 16, TimeToLive: RETENTION, Ignore: padding)]
pub fn normalize(value: u32, padding: u32) -> u32 {
    value + padding
}

pub fn cache_info() -> usize {
    let count = memoized_size_normalize();
    memoized_flush_normalize();
    count
}

pub fn bypass_cache(value: u32, padding: u32) -> u32 {
    memoized_original_normalize(value, padding)
}
