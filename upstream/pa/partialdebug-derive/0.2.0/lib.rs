use partialdebug::placeholder::PartialDebug;

pub struct Opaque;

#[derive(PartialDebug)]
#[debug_placeholder = "private"]
pub struct Record {
    pub text: String,
    pub unknown: Opaque,
}

#[derive(PartialDebug)]
pub struct Wrapper(pub Option<u32>);

#[cfg(feature = "unstable")]
#[derive(partialdebug::non_exhaustive::PartialDebug)]
pub struct Incomplete {
    pub unknown: Opaque,
}
