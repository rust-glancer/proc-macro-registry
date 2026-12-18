use haste_fhir_serialization_json::derive::{FHIRSerdeDeserialize, FHIRSerdeSerialize};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, FHIRSerdeDeserialize, FHIRSerdeSerialize)]
#[fhir_serialize_type = "primitive"]
pub struct Text {
    pub value: Option<String>,
    pub id: Option<String>,
    pub extension: Option<Vec<String>>,
}

#[derive(Debug, PartialEq, FHIRSerdeDeserialize, FHIRSerdeSerialize)]
#[fhir_serialize_type = "complex"]
pub struct Record {
    #[rename_field = "label"]
    pub text: Option<String>,
}

pub fn exercise() -> Result<(), serde_json::Error> {
    let text = serde_json::from_str::<Text>(r#""sample""#)?;
    assert_eq!(text.value.as_deref(), Some("sample"));
    assert!(!text.empty());
    assert_eq!(serde_json::to_string(&text)?, r#""sample""#);

    let record = Record {
        text: Some(String::from("sample")),
    };
    let json = serde_json::to_string(&record)?;
    assert_eq!(json, r#"{"label":"sample"}"#);
    assert_eq!(serde_json::from_str::<Record>(&json)?, record);
    assert!(Record { text: None }.empty());
    Ok(())
}
