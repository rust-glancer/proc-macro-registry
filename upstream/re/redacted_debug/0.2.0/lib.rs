use redacted_debug::RedactedDebug;

pub struct NoDebug;

#[derive(RedactedDebug)]
pub struct Item<T> {
    pub label: String,
    #[redacted]
    pub secret: T,
}

#[derive(RedactedDebug)]
pub struct Private(#[redacted] pub NoDebug);

pub fn inspect(item: &Item<NoDebug>, tuple: &Private) -> String {
    format!("{item:?} {tuple:?}")
}
