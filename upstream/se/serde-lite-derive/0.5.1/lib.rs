use serde_lite::{Deserialize, Error, Intermediate, Map, Serialize, Update};

#[derive(Debug, PartialEq, Serialize, Deserialize, Update)]
pub struct Row {
    #[serde(rename = "value", update_with = "update_value")]
    pub count: u32,
    pub label: String,
}

fn update_value(target: &mut u32, value: &Intermediate) -> Result<(), Error> {
    *target = u32::deserialize(value)?;
    Ok(())
}

pub fn exercise() -> Result<(), Error> {
    let original = Row {
        count: 2,
        label: String::from("ready"),
    };
    let mut decoded = Row::deserialize(&original.serialize()?)?;
    assert_eq!(decoded, original);
    let mut change = Map::new();
    change.insert_with_static_key("value", 3_u32.serialize()?);
    decoded.update(&Intermediate::Map(change))?;
    assert_eq!(decoded.count, 3);
    assert_eq!(decoded.label, original.label);
    Ok(())
}
