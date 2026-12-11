use controlled_option::Niche;
use std::num::NonZeroU32;

#[derive(Niche)]
pub struct Record {
    #[niche]
    key: NonZeroU32,
    #[niche]
    value: u32,
}

#[derive(Niche)]
pub struct Wrap<T>(#[niche] T)
where
    T: Niche;
