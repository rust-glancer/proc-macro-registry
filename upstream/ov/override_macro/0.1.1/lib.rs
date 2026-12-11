use override_macro::{overridable, override_with};

pub mod other {
    #[override_macro::overridable(mod = other)]
    pub trait Source {
        fn fetch(&self) -> u32 {
            1
        }
    }
}

#[overridable]
pub trait Target {
    fn fetch(&self) -> u32;
}

pub struct Value;

impl other::Source for Value {}

#[override_with(other::Source)]
impl Target for Value {}

pub fn fetch(value: &Value) -> u32 {
    Target::fetch(value)
}
