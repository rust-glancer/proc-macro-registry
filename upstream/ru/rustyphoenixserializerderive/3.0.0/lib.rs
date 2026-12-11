use rustyphoenixserializer::{
    DataFromInt, DataToInt, File, SerializeIter, SerializeIterMut, Serializer,
};
use rustyphoenixserializerderive::PhoenixSerializer;

#[derive(PhoenixSerializer)]
pub struct Record {
    pub id: u16,
    pub text: String,
}

#[derive(PhoenixSerializer)]
pub enum Flag {
    Ready = 7,
    Busy = 9,
}
