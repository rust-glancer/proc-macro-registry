#[obce::definition(id = 23)]
pub trait Reader {
    fn read(&self, key: u32) -> u32;
}

pub const READER_ID: u16 = obce::id!(Reader);
pub const READ_ID: u16 = obce::id!(Reader::read);
