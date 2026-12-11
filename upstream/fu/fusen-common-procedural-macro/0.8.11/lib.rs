use fusen_common_procedural_macro::StrategyDebug;

#[derive(StrategyDebug)]
pub struct Config {
    pub port: u16,
    #[strategy(ignore)]
    pub hidden: String,
}
