use derived_deref::{Deref, DerefMut};

#[derive(Deref, DerefMut)]
pub struct Tuple<'a>(pub bool, #[target] &'a mut [u8]);

#[derive(Deref)]
pub struct Named<'a> {
    #[target]
    values: &'a [u8],
    pub checksum: u32,
}

pub fn set_first(mut wrapper: Tuple<'_>) {
    wrapper[0] = 3;
}
