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
