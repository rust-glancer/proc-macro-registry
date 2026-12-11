use mavryk_data_encoding::enc::{BinResult, BinWriter};
use mavryk_data_encoding::encoding::{Encoding, HasEncoding};
use mavryk_data_encoding::nom::{NomReader, NomResult};

#[derive(HasEncoding, NomReader, BinWriter)]
pub struct Record {
    pub sequence: u32,
    pub enabled: bool,
    #[encoding(skip)]
    pub cached: u16,
}

pub fn encode(record: &Record, out: &mut Vec<u8>) -> BinResult {
    record.bin_write(out)
}

pub fn decode(bytes: &[u8]) -> NomResult<'_, Record> {
    Record::nom_read(bytes)
}

pub fn schema() -> Encoding {
    Record::encoding()
}
