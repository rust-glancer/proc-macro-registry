use xdr_rs_serialize::de::{read_fixed_opaque, read_fixed_opaque_json, XDRIn};
use xdr_rs_serialize::error::Error;
use xdr_rs_serialize::ser::{write_fixed_opaque, write_fixed_opaque_json, Write, XDROut};
use xdr_rs_serialize_derive::{XDRIn, XDROut};

#[derive(XDRIn, XDROut)]
pub struct Record {
    pub id: u32,
    #[array(fixed = 4)]
    pub bytes: Vec<u8>,
}

#[derive(XDRIn, XDROut)]
pub enum State {
    Ready = 1,
    Busy = 2,
}

pub fn write_record(value: &Record) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    value.write_xdr(&mut bytes)?;
    Ok(bytes)
}

pub fn read_record(bytes: &[u8]) -> Result<(Record, u64), Error> {
    Record::read_xdr(bytes)
}
