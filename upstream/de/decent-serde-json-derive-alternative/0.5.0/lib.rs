#[derive(
    decent_serde_json_derive_alternative::FromJson, decent_serde_json_derive_alternative::ToJson,
)]
pub struct Item {
    pub id: u32,
    pub name: String,
}
