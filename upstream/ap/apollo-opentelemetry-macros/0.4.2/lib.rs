use apollo_opentelemetry::{span, traced};

#[traced("request", "count" = count)]
pub fn request(count: u32) -> u32 {
    count
}

pub fn create(name: &'static str) {
    let _span = span!(name);
}
