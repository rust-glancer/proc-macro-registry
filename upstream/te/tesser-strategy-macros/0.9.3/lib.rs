extern crate self as tesser_strategy;

use std::sync::Arc;

pub type StrategyResult<T> = Result<T, ()>;

pub trait Strategy {
    fn configure(&mut self, params: toml::Value) -> StrategyResult<()>;
}

pub trait StrategyFactory {
    fn canonical_name(&self) -> &'static str;
    fn aliases(&self) -> &'static [&'static str];
    fn build(&self, params: toml::Value) -> StrategyResult<Box<dyn Strategy>>;
}

pub fn register_strategy_factory(_factory: Arc<dyn StrategyFactory>) {}

#[derive(Default)]
pub struct Alpha;

impl Strategy for Alpha {
    fn configure(&mut self, _params: toml::Value) -> StrategyResult<()> {
        Ok(())
    }
}

tesser_strategy_macros::register_strategy!(Alpha, "alpha", aliases = ["first", "legacy"]);
