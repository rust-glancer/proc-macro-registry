use url::Url;
use url_static::url;

pub fn endpoint() -> Url {
    url!(concat!("https://example.org", "/api"))
}
