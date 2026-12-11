#[derive(plutus_data::ToPlutusDataDerive, plutus_data::FromPlutusDataDerive)]
pub struct Entry {
    pub id: u64,
    #[base_16]
    pub key: String,
}
