use marshall_derive::Marshall;

#[derive(Marshall)]
pub struct Payload {
    pub number: u32,
}

#[derive(Marshall)]
pub struct Package {
    #[marshall(nested)]
    pub content: Payload,
    #[marshall(ignore)]
    pub label: String,
}
