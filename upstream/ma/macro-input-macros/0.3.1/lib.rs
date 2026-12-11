#[derive(macro_input::MacroInput)]
#[macro_input(rename = "Options")]
pub struct Options {
    #[macro_input(rename = "limit")]
    pub count: i32,
    #[macro_input(default_value = false)]
    pub active: bool,
    pub verbose: Option<()>,
}
