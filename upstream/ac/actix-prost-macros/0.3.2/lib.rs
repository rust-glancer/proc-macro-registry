#[actix_prost_macros::serde(rename_all = "snake_case")]
pub struct Stats {
    pub read_count: u64,
    pub file_name: String,
}
