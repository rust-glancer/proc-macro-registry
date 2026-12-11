use da_rs::{Model, Signature};

#[Model("A record")]
pub struct Record {
    #[field(desc = "An identifier")]
    pub id: u8,
}

#[Signature("Answer a query")]
pub struct Query {
    #[input]
    text: String,

    #[output(desc = "Result")]
    items: Vec<String>,
}
