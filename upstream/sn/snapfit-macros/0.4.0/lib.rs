use snapfit::{container, static_dispatch};
use std::sync::Arc;

#[static_dispatch]
pub trait Report {
    fn run(&self, count: u32) -> String;
}

pub struct Config;

impl Config {
    fn new() -> Self {
        Self
    }
}

pub struct Worker(Arc<Config>);

impl Worker {
    fn new(config: Arc<Config>) -> Self {
        Self(config)
    }
}

#[container]
pub struct App {
    #[singleton]
    config: Arc<Config>,
    #[singleton(deps = [config])]
    worker: Arc<Worker>,
}

pub fn config_from_container() -> Arc<Config> {
    App::new().get_worker().0.clone()
}
