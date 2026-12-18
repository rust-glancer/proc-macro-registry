#[derive(fig::ToValue, fig::FromValue)]
pub struct Config {
    #[fig(rename = "displayName")]
    pub display_name: String,
    pub label: Option<String>,
    #[fig(skip)]
    pub internal: bool,
}

#[derive(fig::ToValue, fig::FromValue)]
pub struct Wrapper<T>(pub T);

#[derive(fig::ToValue, fig::FromValue)]
pub enum Choice {
    First,
    Second(u32),
}
