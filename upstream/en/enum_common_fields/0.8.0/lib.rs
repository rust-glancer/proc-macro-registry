use enum_common_fields::EnumCommonFields;

pub struct Inner {
    pub key: String,
}

#[derive(EnumCommonFields)]
#[common_field(own key: String)]
pub enum Event {
    Attached(Inner),
    Inline { key: String },
}

#[derive(EnumCommonFields)]
#[common_field(key as key_text: str)]
#[common_field(mut_only key as edit: str)]
#[common_field(own_only count as take_count: u32)]
pub enum Counter {
    Item { key: String, count: u32 },
}
