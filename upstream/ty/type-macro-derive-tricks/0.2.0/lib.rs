use type_macro_derive_tricks::macro_derive;

macro_rules! scalar {
    () => {
        u32
    };
}

#[macro_derive(Clone, Debug)]
pub struct Record {
    pub value: scalar!(),
}
