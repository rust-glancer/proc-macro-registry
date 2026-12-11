use deserialize_untagged_verbose_error::DeserializeUntaggedVerboseError as Verbose;

#[derive(Debug, Verbose)]
pub enum Input<T> {
    #[serde(skip_deserializing)]
    Ignore(bool),
    #[serde(deserialize_with = "read_value")]
    Value(T),
    Named {
        #[serde(rename = "text")]
        name: String,
    },
}

fn read_value<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    T::deserialize(deserializer)
}

#[test]
fn successful_decodes_and_detailed_variant_errors() {
    assert!(matches!(
        serde_json::from_str::<Input<u32>>("42").unwrap(),
        Input::Value(42)
    ));
    assert!(matches!(
        serde_json::from_str::<Input<u32>>(r#"{"text":"ok"}"#).unwrap(),
        Input::Named { name } if name == "ok"
    ));
    let message = serde_json::from_str::<Input<u32>>("true")
        .unwrap_err()
        .to_string();
    assert!(message.contains("Value"));
    assert!(message.contains("Named"));
    assert!(!message.contains("Ignore"));
}
