#[optfield::optfield(pub Options, from, merge_fn = pub apply, rewrap)]
pub struct Settings {
    pub verbose: bool,
    pub port: Option<u16>,
}

#[optfield::optfield(pub(crate) PartialPair)]
struct Pair(pub u32, Option<u64>);

pub fn apply_settings(settings: &mut Settings, other: Settings) {
    settings.apply(Options::from(other));
}

pub fn first() -> Option<u32> {
    PartialPair(Some(1), None).0
}
