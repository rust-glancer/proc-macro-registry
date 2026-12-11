use rust_utils::{chainable, config, encapsulated, new_default, New};

#[derive(Default, New)]
pub struct Record {
    pub index: u32,
}

pub struct StartsEmpty;

impl StartsEmpty {
    pub const fn new() -> Self {
        Self
    }
}

new_default!(StartsEmpty);

#[chainable]
pub struct Builder {
    #[chainable(collapse_option)]
    item: Option<String>,
}

#[encapsulated]
pub struct Handle {
    #[getter(copy_val)]
    #[setter]
    index: u32,
}

#[config(file_name = "prefs.ron", save_dir = "fixture", cfg_type(ron))]
#[derive(Default)]
pub struct Preferences {
    pub index: u32,
}

#[derive(Default, New)]
pub struct Pair<T, U> {
    pub first: T,
    pub second: U,
}

pub fn default_pair() -> Pair<u32, String> {
    Pair::new()
}
