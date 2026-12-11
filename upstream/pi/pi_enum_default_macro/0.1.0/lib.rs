use pi_enum_default_macro::EnumDefault;

#[derive(EnumDefault)]
pub enum Named {
    Idle { value: u32, text: String },
    Active,
}

#[derive(EnumDefault)]
pub enum Tuple {
    Idle(u32, String),
    Active,
}

#[derive(EnumDefault)]
pub enum Unit {
    Idle,
    Active,
}

pub fn defaults() -> (Named, Tuple, Unit) {
    (Named::default(), Tuple::default(), Unit::default())
}
