use std::{borrow::Cow, collections::BTreeMap};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

mod codec {
    use super::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(v: &u32, s: S) -> Result<S::Ok, S::Error> {
        v.serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
        u32::deserialize(d)
    }

    pub fn empty(value: &u32) -> bool {
        *value == 0
    }

    pub fn zero() -> u32 {
        0
    }
}

#[derive(Serialize, Deserialize)]
pub struct Packet {
    #[serde(rename = "wire", with = "codec")]
    pub value: u32,
}

#[derive(Serialize, Deserialize)]
pub struct Direct {
    #[serde(
        serialize_with = "codec::serialize",
        deserialize_with = "codec::deserialize",
        default = "codec::zero",
        skip_serializing_if = "codec::empty"
    )]
    pub value: u32,
}

#[test]
fn callers_can_use_the_serde_traits() {
    fn has_traits<T: serde::Serialize + serde::de::DeserializeOwned>() {}
    has_traits::<Packet>();
    has_traits::<Direct>();
}

#[derive(Deserialize)]
pub struct BorrowedWire<'a> {
    pub text: Option<&'a str>,
}

#[derive(Deserialize)]
pub struct StaticWire {
    pub text: &'static str,
}

#[derive(Deserialize)]
pub struct ConstWire<const N: usize> {
    pub text: String,
}

fn deserialize_wire<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BorrowedWire<'de>, D::Error> {
    BorrowedWire::deserialize(deserializer)
}

fn deserialize_static<D: Deserializer<'static>>(deserializer: D) -> Result<StaticWire, D::Error> {
    StaticWire::deserialize(deserializer)
}

fn deserialize_const<'de, D: Deserializer<'de>>(deserializer: D) -> Result<ConstWire<3>, D::Error> {
    ConstWire::<3>::deserialize(deserializer)
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Envelope<'a, 'b, T: Clone, const N: usize>
where
    T: Send,
{
    #[serde(alias = "name")]
    pub key: &'a str,
    pub bytes: Option<&'b [u8]>,
    pub data: Vec<T>,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", content = "data")]
pub enum Message<T, U = String> {
    #[serde(rename = "item")]
    Item(T),
    List(Vec<U>),
}

#[derive(Deserialize)]
pub enum Text<'a> {
    #[serde(borrow)]
    Label(std::borrow::Cow<'a, str>),
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Defaults<T> {
    pub data: Option<T>,
}

#[derive(Serialize)]
#[serde(bound = "")]
pub struct Marker<T>(std::marker::PhantomData<T>);

pub fn envelope<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Envelope<'de, 'de, u32, 4>, D::Error> {
    Envelope::deserialize(deserializer)
}

#[test]
fn trait_bounds_match_the_data() {
    fn check<'a, T: Serialize + Deserialize<'a>>() {}
    fn serialize<T: Serialize>() {}
    struct Opaque;

    check::<Message<u32>>();
    serialize::<Marker<Opaque>>();
    check::<Tag<Opaque>>();
    check::<Request<u32>>();
}

#[derive(Deserialize)]
pub struct Record<'a> {
    #[serde(borrow)]
    pub fields: Vec<BorrowedWire<'a>>,
    #[serde(borrow, default)]
    pub doc: Option<Cow<'a, str>>,
    #[serde(borrow)]
    pub aliases: Vec<&'a str>,
}

#[derive(Serialize)]
pub struct Curve<T> {
    pub points: Vec<[T; 4]>,
    pub last: Option<Vec<T>>,
}

#[derive(Serialize, Deserialize)]
pub struct Tag<T>(std::marker::PhantomData<T>);

mod context {
    #[derive(serde::Serialize, serde::Deserialize)]
    pub struct Context;
}

#[derive(Serialize, Deserialize)]
pub struct Request<T> {
    pub context: context::Context,
    pub message: T,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Term<T> {
    pub value: T,
}

pub fn write_term<S: Serializer>(value: &Term<u32>, serializer: S) -> Result<S::Ok, S::Error> {
    Term::serialize(value, serializer)
}

pub fn read_term<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Term<u32>, D::Error> {
    Term::deserialize(deserializer)
}

fn from_number<'de, D: Deserializer<'de>, T: From<u32>>(d: D) -> Result<T, D::Error> {
    u32::deserialize(d).map(T::from)
}

#[derive(Deserialize)]
#[serde(transparent)]
pub struct Converted<T: From<u32>> {
    #[serde(deserialize_with = "from_number")]
    pub value: T,
}

#[derive(Deserialize)]
pub struct Metadata<'a> {
    #[serde(borrow)]
    pub flags: Vec<(&'a str, BorrowedWire<'a>)>,
}

#[derive(Serialize, Deserialize)]
pub struct Index<K: Ord, V> {
    pub names: BTreeMap<K, (K, V)>,
    pub entries: Box<[Option<V>]>,
}

#[test]
fn the_codec_converts_values_without_deserializing_them() {
    struct Number;
    impl From<u32> for Number {
        fn from(_: u32) -> Self {
            Number
        }
    }
    fn accepts_values<T: serde::de::DeserializeOwned>() {}
    accepts_values::<Converted<Number>>();
    accepts_values::<Index<u32, u32>>();
}

#[derive(Serialize, Deserialize)]
pub struct Table<K, V> {
    pub rows: Vec<V>,
    pub key: std::marker::PhantomData<K>,
}

pub trait HasTangent {
    type Tangent;
}

#[derive(Serialize, Deserialize)]
pub struct Derivative<T: HasTangent> {
    pub value: T,
    pub derivative: T::Tangent,
}

impl HasTangent for u32 {
    type Tangent = u16;
}

pub fn check_generic_bounds() {
    struct KeyOnly;
    fn check<T: Serialize + serde::de::DeserializeOwned>() {}
    check::<Table<KeyOnly, u8>>();
    check::<Derivative<u32>>();
}

#[derive(Serialize, Deserialize)]
pub struct Tree<T> {
    pub children: Vec<Self>,
    pub marker: std::marker::PhantomData<T>,
}
