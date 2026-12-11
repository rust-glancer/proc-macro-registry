use yaserde::{
    DefaultYaSerde as ExistingText, HexBinaryYaSerde as FlagsXml, PrimitiveYaSerde as PrimitiveXml,
    YaDeserialize as ReadXml, YaSerialize as WriteXml,
};

fn default_label() -> String {
    "unknown".into()
}

#[derive(Debug, PartialEq, ReadXml, WriteXml)]
#[yaserde(rename = "entry")]
pub struct Entry {
    #[yaserde(attribute = true)]
    pub id: u8,
    #[yaserde(default = "default_label")]
    pub label: String,
}

#[derive(Debug, PartialEq, PrimitiveXml)]
pub struct Code(pub u32);

#[derive(Debug, PartialEq, ExistingText)]
pub struct Token(pub u32);

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.0, f)
    }
}

impl std::str::FromStr for Token {
    type Err = std::num::ParseIntError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

#[derive(Debug, PartialEq, FlagsXml)]
pub struct Mask(pub u32);

impl Mask {
    fn from_bits(bits: u32) -> Option<Self> {
        (bits <= 3).then_some(Self(bits))
    }
}

#[test]
fn aliases_expose_full_and_scalar_xml_traits() {
    let entry: Entry = yaserde::de::from_str(r#"<entry id="5" />"#).unwrap();
    assert_eq!(
        entry,
        Entry {
            id: 5,
            label: "unknown".into()
        }
    );
    let xml = yaserde::ser::to_string(&entry).unwrap();
    assert!(xml.contains(r#"id="5""#));

    fn check<T: yaserde::YaSerialize + yaserde::YaDeserialize>() {}
    check::<Code>();
    check::<Token>();
    check::<Mask>();
    assert_eq!("11".parse::<Code>().unwrap(), Code(11));
    assert_eq!(Mask(3).to_string(), "03");
}
