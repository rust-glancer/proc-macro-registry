#[derive(
    derive_serialize_into::SerializeInto,
    derive_serialize_into::DeserializeFrom,
    derive_serialize_into::FromInner,
    derive_serialize_into::IntoInner,
)]
pub struct Name(String);

#[derive(derive_serialize_into::DeserializeTryFrom, derive_serialize_into::TryFromInner)]
#[try_from_inner = "nonempty"]
pub struct Label(String);

fn nonempty(label: &str) -> bool {
    !label.is_empty()
}

pub fn verify() {
    fn serializable<T: serde::Serialize + for<'de> serde::Deserialize<'de>>() {}
    fn deserialize<T: for<'de> serde::Deserialize<'de>>() {}
    serializable::<Name>();
    deserialize::<Label>();
}
