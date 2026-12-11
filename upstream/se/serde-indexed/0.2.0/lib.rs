use serde_indexed::{DeserializeIndexed, SerializeIndexed};

#[derive(Debug, PartialEq, SerializeIndexed, DeserializeIndexed)]
#[serde_indexed(auto_index, offset = 4)]
pub struct Record {
    pub first: u16,
    #[serde(skip(no_increment))]
    pub temp: bool,
    pub second: u16,
}

#[derive(Debug, PartialEq, SerializeIndexed, DeserializeIndexed)]
pub struct Explicit {
    #[serde(index = 7)]
    pub value: u16,
}

pub fn exercise() -> Result<(), serde_json::Error> {
    let record = Record {
        first: 13,
        temp: true,
        second: 40,
    };
    let json = serde_json::to_string(&record)?;
    assert_eq!(json, r#"{"4":13,"5":40}"#);
    assert_eq!(
        serde_json::from_str::<Record>(&json)?,
        Record {
            temp: false,
            ..record
        },
    );

    let explicit = Explicit { value: 23 };
    let json = serde_json::to_string(&explicit)?;
    assert_eq!(json, r#"{"7":23}"#);
    assert_eq!(serde_json::from_str::<Explicit>(&json)?, explicit);
    Ok(())
}
