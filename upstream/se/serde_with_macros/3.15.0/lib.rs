use serde::{Deserialize, Serialize};
use serde_with::{
    apply, serde_as, skip_serializing_none, DeserializeFromStr as FromText, DisplayFromStr,
    SerializeDisplay as ToText, SerializeDisplayAlt as ToAltText,
};
use std::{fmt, str::FromStr};

#[derive(Debug, PartialEq, ToText, FromText)]
pub struct Quantity<T>(T)
where
    T: Copy;

impl<T: Copy + fmt::Display> fmt::Display for Quantity<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<T: Copy + FromStr> FromStr for Quantity<T> {
    type Err = T::Err;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

#[derive(ToAltText)]
pub struct Hex(u32);

impl fmt::Display for Hex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            return write!(f, "0x{:x}", self.0);
        }
        write!(f, "{}", self.0)
    }
}

#[serde_as]
#[skip_serializing_none]
#[derive(Serialize, Deserialize)]
pub struct Wire {
    #[serde_as(as = "DisplayFromStr")]
    pub numeric: u32,
    pub optional: Option<u32>,
    #[serialize_always]
    pub explicit: Option<u32>,
}

fn default_count() -> u64 {
    3
}

#[apply(u64 => #[serde(default = "default_count")])]
#[derive(Deserialize)]
pub struct Settings {
    pub value: u64,
    #[serde_with(skip_apply)]
    pub priority: u64,
}

#[test]
fn callers_can_use_the_serde_impls_and_attributes() {
    assert_eq!(serde_json::to_string(&Quantity(7u32)).unwrap(), r#""7""#);
    assert_eq!(
        serde_json::from_str::<Quantity<u32>>(r#""7""#).unwrap(),
        Quantity(7)
    );
    assert_eq!(serde_json::to_string(&Hex(31)).unwrap(), r#""0x1f""#);

    let wire = Wire {
        numeric: 1,
        optional: None,
        explicit: None,
    };
    assert_eq!(
        serde_json::to_value(wire).unwrap(),
        serde_json::json!({"numeric": "1", "explicit": null})
    );
    let settings = serde_json::from_str::<Settings>(r#"{"priority":5}"#).unwrap();
    assert_eq!(settings.value, 3);
    assert!(serde_json::from_str::<Settings>("{}").is_err());
}

#[derive(FromText)]
struct Tagged<T: Clone + Send, Marker, const N: usize = 2>(
    T,
    std::marker::PhantomData<(Marker, [(); N])>,
);

impl<T: FromStr + Clone + Send, Marker, const N: usize> FromStr for Tagged<T, Marker, N> {
    type Err = T::Err;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Self(text.parse()?, std::marker::PhantomData))
    }
}

#[test]
fn deserialization_keeps_type_parameters() {
    let value = serde_json::from_str::<Tagged<u32, ()>>(r#""7""#).unwrap();
    assert_eq!(value.0, 7);
}
