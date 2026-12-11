use brz_http_server::{RegistryError, Router, Text, get, handlers, registry};

registry!(group = api, dependencies(label: &'static str));

#[get("/status", access = public, group = api)]
async fn status(#[inject(label)] label: &str) -> Text {
    Text(label.into())
}

pub fn router() -> Result<Router, RegistryError> {
    handlers!(label = "ready"; group = api)
}
