use std::collections::HashMap;
use std::hash::Hash;

#[derive(logisheets_workbook_derives::MapObj)]
pub struct Key {
    name: String,
    weight: f64,
}

pub fn verify() -> HashMap<Key, u32> {
    HashMap::from([(
        Key {
            name: String::from("row"),
            weight: 1.5,
        },
        1,
    )])
}
