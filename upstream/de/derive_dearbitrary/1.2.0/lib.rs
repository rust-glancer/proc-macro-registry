use dearbitrary::Dearbitrary;

#[derive(derive_dearbitrary::Dearbitrary)]
pub struct Message {
    pub tag: u8,
    pub name: String,
}

#[derive(derive_dearbitrary::Dearbitrary)]
pub struct Wrapper(pub u32);
