pub enum HotSwapClass {
    Free,
    RequiresRestart { reason: &'static str },
}

pub enum SwapDecision {
    Free,
    RequiresRestart(Vec<&'static str>),
}

pub trait HotSwapClassifier {
    const FIELD_CLASSES: &'static [(&'static str, HotSwapClass)];
    fn classify_change(&self, new: &Self) -> SwapDecision;
}

#[derive(pleme_hotswap_derive::HotSwap)]
pub struct Config {
    #[hot_swap]
    pub cache: u64,
    #[restart_required(reason = "port changed")]
    pub port: u16,
}
