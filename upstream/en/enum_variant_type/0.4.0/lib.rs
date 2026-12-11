use enum_variant_type::EnumVariantType;

pub trait Marker {}

#[derive(EnumVariantType)]
#[evt(derive(Clone), implement_marker_traits(Marker))]
pub enum Event {
    Empty,
    Pair(u32, u64),
    Data {
        count: u32,
    },
    #[evt(skip)]
    Hidden,
}

pub fn extract(event: Event) -> Result<Pair, Event> {
    Pair::try_from(event)
}

#[derive(EnumVariantType)]
#[evt(module = "signals")]
pub enum Signal {
    Start,
    Stop,
}

pub fn extract_stop(signal: Signal) -> Result<signals::Stop, Signal> {
    signals::Stop::try_from(signal)
}
