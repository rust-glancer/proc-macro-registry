use cached::macros::{cached, concurrent_cached, once};

fn should_refresh(refresh: bool) -> bool {
    refresh
}

#[cached(max_size = 4, sync_writes = true)]
pub(crate) fn square(value: u32) -> u32 {
    value * value
}

#[once(force_refresh = { should_refresh(refresh) })]
async fn total(refresh: bool) -> u32 {
    if refresh { 5 } else { 4 }
}

#[concurrent_cached(max_size = 16, shards = 4)]
fn increment(value: u32) -> u32 {
    value + 1
}

pub struct Counter(u32);

impl Counter {
    #[once(in_impl = true, companions = false)]
    pub fn count(&self, base: u32) -> u32 {
        self.0 + base
    }
}

pub async fn use_companions(counter: &Counter) -> (u32, u32, u32, u32, u32) {
    (
        square_no_cache(4),
        square_prime_cache(3),
        total_prime_cache(false).await,
        increment_prime_cache(1),
        counter.count_no_cache(10),
    )
}

#[cached(companions_vis = "pub(crate)")]
fn convert(item: u32) -> u32 {
    item
}

#[once(companions_vis = "")]
pub async fn sample() -> u32 {
    1
}

pub async fn use_visibility_overrides() -> (u32, u32) {
    (convert_prime_cache(2), sample_prime_cache().await)
}
