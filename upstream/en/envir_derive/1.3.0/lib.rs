use std::collections::HashMap;

fn load_host(vars: &HashMap<String, String>) -> envir::Result<String> {
    Ok(vars.get("APP_HOST").cloned().unwrap_or_default())
}

fn omit_port(port: &u16) -> bool {
    *port == 0
}

#[derive(envir::Deserialize, envir::Serialize)]
#[envir(prefix = "APP_")]
pub struct Settings {
    #[envir(load_with = "load_host")]
    pub host: String,
    #[envir(default = "8080", skip_export_if = "omit_port")]
    pub port: u16,
    #[envir(name = "PATHS", separator = ':')]
    pub paths: Vec<String>,
}
