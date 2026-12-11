#[botx_api_framework::button_data]
pub struct Data {
    pub label: String,
}

pub fn payload(label: String) -> serde_json::Value {
    Data {
        label,
        type_id: DataTypeId::default(),
    }
    .into()
}
