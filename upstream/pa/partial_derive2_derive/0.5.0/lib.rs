use partial_derive2::{HasPartial, Partial};

#[derive(Partial)]
#[partial(from, diff)]
#[partial_derive(Clone)]
pub struct Config {
    #[partial_default(42)]
    pub attempts: u64,
    pub name: Option<String>,
}

pub fn merge(config: Config, partial: PartialConfig) -> Config {
    config.merge_partial(partial)
}
