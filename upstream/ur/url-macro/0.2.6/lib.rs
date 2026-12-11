use url::Url;
use url_macro::url;

pub fn search() -> Url {
    url!("https://example.org/search?q=rust#reply")
}
