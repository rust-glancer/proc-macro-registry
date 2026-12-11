use optional_struct::{optional_struct, Applicable};

#[optional_struct]
pub struct Network {
    pub port: u16,
}

#[optional_struct(Settings)]
pub struct Config {
    pub name: String,
    pub attempts: Option<u8>,
    #[optional_rename(OptionalNetwork)]
    pub network: Network,
    #[optional_skip_wrap]
    pub enabled: bool,
}

pub fn update(config: &mut Config, patch: Settings) {
    patch.apply_to(config);
}

#[optional_struct::optional_struct]
pub struct Generic<T> {
    pub value: T,
}

pub fn apply_generic(target: &mut Generic<u32>, patch: OptionalGeneric<u32>) {
    optional_struct::Applicable::apply_to(patch, target);
}
