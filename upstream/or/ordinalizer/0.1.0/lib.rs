use ordinalizer::Ordinal;

#[derive(Ordinal)]
pub enum Choice {
    First,
    Second(u32),
    Third { label: String },
}

#[derive(Ordinal)]
#[repr(u8)]
pub enum Code {
    First = 8,
    Second = 2,
}

pub fn position(choice: &Choice, code: &Code) -> (usize, usize) {
    (choice.ordinal(), code.ordinal())
}
