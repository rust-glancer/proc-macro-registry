#[derive(oxfmt::Serializable, oxfmt::Deserializable)]
#[oxfmt(header = "DATA", version = 2)]
pub struct Data {
    #[oxfmt(mapping = oxfmt::Field::U16)]
    pub id: u16,
}

#[derive(Clone, Copy, oxfmt::Serializable)]
#[repr(u8)]
pub enum Code {
    Ready,
    Busy,
}
