use sort_by_derive::{EnumAccessor, EnumSequence, SortBy};

#[derive(EnumAccessor, EnumSequence, SortBy)]
#[accessor(size as length: u16, only(First, Last))]
#[sort_by(enum_sequence(), length())]
pub enum Sample {
    First { size: u16, count: u16 },
    Empty,
    Last { size: u16 },
}

#[derive(SortBy)]
pub struct Indexed<T: Ord + std::hash::Hash> {
    #[sort_by]
    key: T,
    #[sort_by]
    index: u32,
    pub payload: f32,
}

pub fn sequence(sample: &Sample) -> usize {
    sample.enum_sequence()
}

pub fn adjust(sample: &mut Sample) -> Option<&mut u16> {
    sample.length_mut()
}

#[derive(sort_by_derive::SortBy)]
#[sort_by(0)]
pub struct Tuple(pub u32, pub String);
