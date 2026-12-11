use env_url::{url, EnvURL, ServiceURL};

#[derive(EnvURL)]
#[env_url(default = "https://example.test/api", env_prefix = "SERVICE")]
pub struct Service;

pub fn endpoint() -> Result<url::Url, url::ParseError> {
    Service::service_url()
}
