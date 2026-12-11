use gostd_derive::Fmt;

#[derive(Fmt)]
pub enum Stop {
    First,
    Second,
}

impl Stop {
    #[allow(non_snake_case)]
    pub fn String(&self) -> String {
        match self {
            Self::First => "first",
            Self::Second => "second",
        }
        .to_owned()
    }
}
