use lilyco::prelude::{App, ValueEnum};

#[derive(App)]
#[app(name = "launch", about = "An example", safety = "confirm")]
pub struct Launch {
    #[arg(range = 0..=10, default = 2)]
    pub count: u8,
    pub dry_run: bool,
    pub title: Option<String>,
}

#[derive(App)]
#[app(run = "launch")]
#[view(id = "items", title = "Items")]
pub struct Info {
    pub name: String,
}

fn launch(
    app: &Info,
    _: &lilyco::__core::Context,
) -> Result<serde_json::Value, lilyco::__core::AppError> {
    Ok(serde_json::json!(app.name))
}

#[derive(ValueEnum)]
pub enum Encoding {
    Av1,
    H264,
    FastMode,
}
