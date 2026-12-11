use nom_derive::{nom, Nom, NomBE, NomLE, Parse};

#[derive(Nom)]
pub struct Packet {
    pub id: u32,
    #[nom(Count(2))]
    pub values: Vec<u8>,
}

#[derive(NomBE)]
pub struct Header(pub u16);

#[derive(NomLE)]
#[nom(GenericErrors)]
pub struct Trailer(pub u32);

#[derive(Nom)]
#[nom(ExtraArgs(endian: nom::number::Endianness), SetEndian(endian))]
pub struct Word(pub u16);

pub fn word(input: &[u8], endian: nom::number::Endianness) -> nom::IResult<&[u8], Word> {
    Word::parse(input, endian)
}

pub fn header(input: &[u8]) -> nom::IResult<&[u8], Header> {
    Header::parse(input)
}

pub fn trailer(input: &[u8]) -> nom::IResult<&[u8], Trailer> {
    Trailer::parse_le(input)
}
