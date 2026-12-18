#[derive(cistell_macros::Config)]
#[config(prefix = "APP", group = "SERVER")]
pub struct Settings {
    #[config(default = 8080)]
    pub port: u16,
    pub title: Option<String>,
}
