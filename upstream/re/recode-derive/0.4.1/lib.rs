#[derive(recode::Recode)]
pub struct Pair {
    pub sequence: u32,
    pub flags: u16,
}

#[derive(recode::Encoder)]
pub struct EncoderOnly {
    pub length: u32,
}

#[derive(recode::Decoder)]
pub struct DecoderOnly {
    pub length: u32,
}
