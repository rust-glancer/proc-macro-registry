#![allow(deprecated)]

use binary_util::{
    interfaces::{Reader, Writer},
    io::{ByteReader, ByteWriter},
    Streamable,
};
use binary_util_derive::{BinaryIo, BinaryStream};

#[derive(BinaryIo)]
pub struct Record {
    pub id: u64,
    #[skip]
    pub cache: bool,
}

#[derive(BinaryStream)]
pub struct Legacy {
    pub id: u64,
}

pub fn output(value: &Record, writer: &mut ByteWriter) -> std::io::Result<()> {
    Writer::write(value, writer)
}

pub fn input(reader: &mut ByteReader) -> std::io::Result<Record> {
    Reader::read(reader)
}
