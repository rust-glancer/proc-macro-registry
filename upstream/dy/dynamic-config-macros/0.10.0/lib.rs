#[dynamic_config::dynamic_config]
#[derive(serde::Deserialize)]
pub struct Settings {
    pub port: u16,
    #[config(secret)]
    #[serde(rename = "tokenValue")]
    pub token: String,
}

pub fn example() {
    let _ = Settings::builder("service");
    let _: Option<std::sync::Arc<Settings>> = Settings::try_current();
    Settings::on_reload(|_previous, _current| {});
}
