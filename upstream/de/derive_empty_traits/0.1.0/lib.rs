pub trait Marker {}
pub trait Close {}

#[derive(derive_empty_traits::EmptyTraits)]
#[empty_traits(Marker)]
#[empty_traits(Close)]
pub struct Receiver;
