#[derive(Default, wezterm_dynamic::ToDynamic, wezterm_dynamic::FromDynamic)]
pub struct Point {
    #[dynamic(rename = "X")]
    pub x: u32,
    #[dynamic(skip)]
    pub cache: u32,
}

#[derive(wezterm_dynamic::ToDynamic, wezterm_dynamic::FromDynamic)]
pub enum Mode {
    Dark,
    Light,
}
