use fallback::FallbackSpec;

#[derive(FallbackSpec)]
pub struct Settings {
    pub retries: u16,
    pub title: String,
}

pub fn retries(input: fallback::Fallback<Settings>) -> Option<u16> {
    <Settings as FallbackSpec>::SpecType::from(input)
        .retries
        .fallback()
}
