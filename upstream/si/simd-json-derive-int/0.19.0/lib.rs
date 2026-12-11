use simd_json_derive::{Deserialize, Serialize};

#[derive(Serialize)]
#[simd_json(rename_all = "camelCase")]
pub struct Shape {
    #[serde(rename = "short")]
    pub name: String,
    #[simd_json(skip_serializing_if = "crate::skip_value")]
    pub value: Option<u64>,
}

fn skip_value(value: &Option<u64>) -> bool {
    value.is_none()
}

#[derive(Deserialize)]
#[simd_json(deny_unknown_fields)]
pub struct View<'a> {
    #[serde(borrow)]
    pub text: &'a str,
}

#[derive(Deserialize)]
pub enum Kind {
    A,
    B,
}

#[derive(Serialize)]
pub struct Count(pub u32);
