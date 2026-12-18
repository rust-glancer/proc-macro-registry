//! The same derived type supports ordinary Serde and collecting several deserialization errors.

use std::borrow::Cow;

#[derive(Debug, eserde::Deserialize)]
pub struct Record<'a> {
    #[serde(borrow)]
    pub text: Cow<'a, str>,
    #[serde(default = "default_count")]
    pub count: u32,
    #[eserde(compat)]
    pub tag: ThirdPartyTag,
}

#[derive(Debug, serde::Deserialize)]
pub struct ThirdPartyTag(pub bool);

fn default_count() -> u32 {
    7
}

#[derive(Debug, eserde::Deserialize)]
#[serde(tag = "kind", content = "payload")]
pub enum Event {
    #[serde(rename = "start")]
    Begin(u32),
}

#[test]
fn both_traits_are_available() {
    fn deserialize<'a, T: serde::Deserialize<'a> + eserde::EDeserialize<'a>>() {}

    deserialize::<Record<'_>>();
    deserialize::<Event>();
    let record = eserde::json::from_str::<Record<'_>>(r#"{"text":"hi","tag":true}"#).unwrap();
    assert_eq!(record.text, "hi");
    assert_eq!(record.count, 7);
    assert!(record.tag.0);
    let errors =
        eserde::json::from_str::<Record<'_>>(r#"{"text":1,"count":false,"tag":true}"#).unwrap_err();
    assert_eq!(errors.into_iter().count(), 2);
}
