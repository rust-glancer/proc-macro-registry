#[derive(cbored::CborRepr)]
#[cborrepr(structure = "array")]
pub struct Entry {
    pub key: u64,
    pub data: String,
}

#[derive(cbored::CborRepr)]
pub struct Count {
    pub value: u64,
}
