use binwrite::{BinWrite, WriterOption};
use std::io::{Result, Write};

fn write_code<W: Write>(code: &u16, writer: &mut W, options: &WriterOption) -> Result<()> {
    code.write_options(writer, options)
}

fn normalize(code: &u16) -> u16 {
    *code
}

#[derive(BinWrite)]
#[binwrite(little)]
pub struct Frame<T>
where
    T: BinWrite,
{
    #[binwrite(big, align(4), with(write_code), preprocessor(normalize))]
    pub code: u16,
    #[binwrite(ignore)]
    pub scratch: u8,
    pub data: T,
}

#[derive(binwrite::BinWrite)]
pub struct Word(pub u16);

pub fn as_writer(value: &Word) -> &impl binwrite::BinWrite {
    value
}
