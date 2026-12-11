use vetis::VetisServer;
use vetis_macros::{http, security, status_pages};

pub fn pages() -> std::collections::HashMap<u16, String> {
    status_pages! { 404 @ "missing.html".to_owned() }
}

pub fn tls(cert: &str, key: &str, ca: &str) -> vetis::VetisResult<vetis::security::SecurityConfig> {
    Ok(security! { cert => cert, key => key, ca_cert => ca })
}

pub async fn server() -> vetis::VetisResult<vetis_tokio::Vetis> {
    http! {
        from_crate => vetis_tokio,
        protos => vec![::http::Version::HTTP_11],
        handler => |_| Box::pin(async { Ok(vetis::Response::builder().text("ok")) }),
    }
    .await
}
