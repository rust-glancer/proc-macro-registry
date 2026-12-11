use merg::Merge;

#[derive(Merge)]
pub struct Settings {
    #[merge(strategy = merg::overwrite)]
    pub port: u16,
    #[merge(skip)]
    pub cached: bool,
}

pub fn check(left: &mut Settings, right: Settings) {
    left.merge(right);
}

#[derive(Merge)]
pub struct Limit(#[merge(strategy = merg::overwrite)] pub u64);
