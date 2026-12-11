use enum_variant_type::EnumVariantType;
use evt_trait_object::Variants;

pub trait Marker {}

#[derive(Debug, EnumVariantType, Variants)]
#[evt(implement_marker_traits(Marker))]
#[variants_trait(Marker)]
pub enum Event {
    Idle,
    Count(u32),
    Named { code: u32 },
}

pub fn boxed(event: Event) -> Box<dyn Marker> {
    event.to_object()
}
