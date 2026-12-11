use abomonation::Abomonation;
use abomonation_derive_ng::Abomonation;

#[derive(Abomonation)]
pub struct Message<T> {
    pub payload: T,
    #[abomonation_skip]
    pub metadata: String,
}

#[derive(Abomonation)]
#[abomonation_bounds(where T: Abomonation + Copy)]
pub struct CopyMessage<T> {
    pub payload: T,
}

#[derive(Abomonation)]
pub struct Marker;

pub fn extent<T: Abomonation>(value: &T) -> usize {
    value.extent()
}

#[derive(Abomonation)]
pub struct Wrapper(String);

pub fn wrapper_extent(value: &Wrapper) -> usize {
    value.extent()
}
