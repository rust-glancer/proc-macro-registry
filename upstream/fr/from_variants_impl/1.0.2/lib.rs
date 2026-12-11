use from_variants::FromVariants;

#[derive(FromVariants)]
pub enum Value {
    Count(u32),
    Text(String),
    #[from_variants(skip)]
    Legacy {
        raw: u32,
    },
    Empty,
}

#[derive(FromVariants)]
#[from_variants(into)]
pub enum Text {
    Label(String),
}

pub fn exercise() -> (Value, Text) {
    (Value::from(2u32), Text::from("hello"))
}
