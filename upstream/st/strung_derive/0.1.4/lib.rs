use strung::prelude::{Strung, STRUNG_POST, STRUNG_PRE};

#[derive(Strung)]
#[strung("[", "]")]
pub struct Record {
    pub id: u8,
    #[igno]
    pub secret: String,
    pub name: String,
}
