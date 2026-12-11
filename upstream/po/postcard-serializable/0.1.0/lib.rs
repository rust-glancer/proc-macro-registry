#[derive(Default)]
pub struct Scratch;

#[derive(
    Default, serde::Serialize, serde::Deserialize, postcard_serializable::PostcardSerializable,
)]
pub struct Record {
    pub id: u16,
    #[serde(skip)]
    pub cache: Scratch,
    pub value: Option<String>,
}
