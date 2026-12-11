pub mod config {
    pub trait ConfigType: Sized {
        fn doc_hint() -> String;
    }
}

#[rustfmt_config_proc_macro::config_type]
pub enum Density {
    #[config_value = "compact"]
    Tight,
    Regular,
    #[doc_hint = "custom-width"]
    Custom(u8),
}

pub fn parse(value: &str) -> Result<Density, &'static str> {
    value.parse()
}
