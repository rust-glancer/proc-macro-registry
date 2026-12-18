#[macro_use]
extern crate derive_is_enum_variant;

#[derive(is_enum_variant)]
pub enum Pet {
    Cat,
    #[is_enum_variant(name = "is_pup")]
    Dog(String),
}

pub fn explicit_predicate(pet: &Pet) -> bool {
    pet.is_pup()
}

#[derive(is_enum_variant)]
pub enum Event<T>
where
    T: Clone,
{
    LoadFailed {
        error: T,
    },
    #[is_enum_variant(skip)]
    Ignored,
}

pub fn is_error(event: &Event<u32>) -> bool {
    event.is_load_failed()
}
