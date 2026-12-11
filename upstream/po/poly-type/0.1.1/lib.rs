#[poly_type::arg(pub type Number { u8 | i8 })]
pub fn into_number(value: _) -> Number {
    match value {
        value::<u8> => value.into(),
        value::<i8> => value.into(),
    }
}
