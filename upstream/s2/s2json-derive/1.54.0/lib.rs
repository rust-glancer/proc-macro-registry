use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Debug, Serialize, Deserialize, s2json::MValueCompatible)]
pub struct Item {
    pub name: Option<String>,
}

#[derive(Default, Clone, Debug, Serialize, Deserialize, s2json::Properties)]
pub struct PropertyItem {
    pub id: u32,
}

#[derive(Default, Clone, Debug, Serialize, Deserialize, s2json::MValue)]
pub struct MItem {
    pub id: u32,
}

#[derive(Default, Clone, Debug, Serialize, Deserialize, s2json::JSONProperties)]
pub struct JsonItem {
    pub id: u32,
}

#[derive(Default, Clone, Debug, Serialize, Deserialize, s2json::ValuePrimitive)]
pub struct PrimitiveItem {
    pub id: u32,
}

pub fn check(item: Item) -> Item {
    let map: s2json::MValue = item.into();
    (&map).into()
}
