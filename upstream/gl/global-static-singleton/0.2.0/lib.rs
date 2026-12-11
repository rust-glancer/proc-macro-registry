use global_static::singleton_fn;

pub struct Config(pub usize);

#[singleton_fn(APP_CONFIG)]
pub fn load() -> Config {
    Config(1)
}

pub fn global() -> &'static global_static::Global<Config> {
    &APP_CONFIG
}
