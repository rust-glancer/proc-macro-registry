use hyperchad_docs_config::ConfigDocSchema;
use hyperchad_docs_config_derive::{ConfigDoc, ConfigDocEnum};
use serde::Serialize;

/// TLS settings.
#[derive(Default, Serialize, ConfigDoc)]
#[config_doc(section = "tls")]
pub struct Tls {
    /// Enables secure connections.
    pub enabled: bool,
}

/// Server settings.
#[derive(Default, Serialize, ConfigDoc)]
#[config_doc(section = "server")]
pub struct Server {
    /// TLS settings.
    #[config_doc(nested)]
    pub tls: Option<Tls>,
    /// Maximum retries.
    pub retries: u32,
}

#[derive(ConfigDocEnum, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    LocalOnly,
    RemoteOnly,
}

pub fn section() -> &'static str {
    Server::section_name()
}

pub fn modes() -> &'static [&'static str] {
    Mode::config_doc_values()
}
