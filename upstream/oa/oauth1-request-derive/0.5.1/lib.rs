pub use oauth1_request as oauth;

#[derive(oauth1_request::Request)]
pub struct Query<'a> {
    #[oauth1(rename = "q", skip_if = str::is_empty)]
    pub term: &'a str,
}

#[derive(oauth::Request)]
#[oauth1(crate = crate::oauth)]
pub struct Filter {
    #[oauth1(fmt = format, skip_if = is_zero)]
    pub value: u32,
    #[oauth1(encoded)]
    pub tag: String,
    #[oauth1(skip)]
    pub cache: Vec<u8>,
}

fn format(value: &u32, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    std::fmt::Display::fmt(value, out)
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

#[derive(oauth1_request::Request)]
pub struct GenericQuery<T: Clone> {
    pub term: T,
}

pub fn as_request<T: Clone + std::fmt::Display>(
    query: &GenericQuery<T>,
) -> &impl oauth1_request::Request {
    query
}
