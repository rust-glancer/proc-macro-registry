#[derive(tui_vfx_core::ConfigSchema)]
pub struct Theme {
    #[config(help = "Foreground intensity")]
    pub intensity: u32,
    pub weight: Option<u32>,
    #[config(hidden)]
    pub source: String,
}

pub fn describe() -> tui_vfx_core::SchemaNode {
    Theme::schema()
}
