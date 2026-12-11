use klickhouse::Row;

#[derive(Row)]
pub struct Record {
    #[klickhouse(rename = "wire", serialize_with = "crate::encode")]
    pub id: u32,
    #[klickhouse(skip)]
    pub marker: u16,
}

fn encode(value: u32) -> klickhouse::Result<klickhouse::Value> {
    Ok(klickhouse::Value::UInt32(value))
}

#[derive(Row)]
pub struct Child {
    pub id: u32,
}

#[derive(Row)]
pub struct NestedRow {
    #[klickhouse(nested)]
    pub children: Vec<Child>,
}

#[derive(Row)]
pub struct FlattenedRow {
    #[klickhouse(flatten)]
    pub children: Child,
}
