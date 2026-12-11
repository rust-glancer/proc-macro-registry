use is_default::IsDefault;

#[derive(IsDefault)]
pub struct Settings {
    pub active: bool,
    pub retries: u32,
}

#[derive(IsDefault)]
pub enum Mode {
    #[is_default]
    Automatic,
    Manual,
}
