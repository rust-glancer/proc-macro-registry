#![allow(dead_code)]

use serde_enum_str::{Deserialize_enum_str, Serialize_enum_str};

#[derive(Deserialize_enum_str, Serialize_enum_str)]
#[serde(rename_all = "snake_case")]
enum State {
    #[serde(alias = "active")]
    Running,
    #[serde(rename = "pause", skip_deserializing)]
    Stalled,
    #[serde(other)]
    Unknown(String),
}

fn check() -> Result<(), serde::de::value::Error> {
    let _: State = "running".parse()?;
    let _: State = State::try_from("active")?;
    let _: State = State::try_from(String::from("future"))?;
    let _: String = State::Unknown(String::from("future")).to_string();
    let _ = serde_json::to_string(&State::Running);
    Ok(())
}
