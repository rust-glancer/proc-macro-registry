use conditional_trait_gen::trait_gen;

pub trait Compact {}

#[trait_gen(T -> u8, u16, u32)]
impl Compact for T {}

pub struct Wrapper<T>(pub T);

pub trait Count {
    fn width(&self) -> u32;
}

#[trait_gen(Item -> u8, u32)]
impl Count for Wrapper<Item> {
    fn width(&self) -> u32 {
        Item::BITS
    }
}

pub fn verify(value: u16, wrapped: Wrapper<u32>) -> (impl Compact, u32) {
    (value, wrapped.width())
}
