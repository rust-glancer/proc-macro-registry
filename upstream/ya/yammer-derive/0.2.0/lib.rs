#[derive(yammer_derive::JsonSchema)]
pub struct Entry {
    pub label: String,
    pub r#type: String,
}
