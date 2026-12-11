use vevtor::Indexable;

#[derive(Indexable, serde::Serialize, serde::Deserialize)]
#[indexable(id_field = "key", collection_field = "index", embed_field = "text")]
pub struct Document {
    pub key: u64,
    pub index: String,
    pub text: String,
}
