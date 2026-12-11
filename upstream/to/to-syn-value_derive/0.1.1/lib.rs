#[derive(to_syn_value_derive::ToDeriveInput)]
pub struct Config {
    pub command: String,
}

pub fn config_syntax() -> syn::DeriveInput {
    Config::to_derive_input()
}

pub mod mode {
    #[derive(to_syn_value_derive::ToDeriveInput)]
    pub enum Mode {
        All,
        Some(u32),
    }

    pub fn mode_syntax() -> syn::DeriveInput {
        Mode::to_derive_input()
    }
}
