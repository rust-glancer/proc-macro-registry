#[derive(chorba::Encode, chorba::Decode)]
pub struct Record {
    pub number: u64,
    pub label: String,
}

#[derive(chorba::Encode, chorba::Decode)]
pub struct Empty;
