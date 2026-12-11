use wasm_transferable::{Deserialize, DeserializeError, Serializer, Transferable};

#[derive(Transferable)]
#[transferable(ser)]
#[transferable(des(where_error(From<DeserializeError>)))]
pub struct Point {
    x: u32,
    y: u32,
}

pub fn transfer(point: Point, serializer: &mut Serializer) {
    serializer
        .transferable::<_, core::convert::Infallible>(point)
        .unwrap();
}

pub fn check_deserializer<D: Deserialize<DeserializeError>>(_: &D) {}
