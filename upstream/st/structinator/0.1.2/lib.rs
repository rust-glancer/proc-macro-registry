use structinator_traits::{NamedField, SpecifyCreatableStruct};

#[structinator::iter_convertable(u8)]
pub struct Settings {
    pub size: u16,
    pub count: u32,
}
