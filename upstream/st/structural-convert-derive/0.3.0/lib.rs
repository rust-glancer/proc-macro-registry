use structural_convert::StructuralConvert;

pub struct Input {
    pub value: u8,
    pub children: Vec<u8>,
}

pub struct Output {
    pub value: u32,
    pub children: Vec<u32>,
}

#[derive(StructuralConvert)]
#[convert(from(Input), into(Output))]
pub struct Record {
    pub value: u16,
    pub children: Vec<u16>,
    #[convert(from(default), into(skip))]
    pub internal: bool,
}

pub struct Large {
    pub value: u32,
}

pub struct Tiny {
    pub value: u8,
}

#[derive(StructuralConvert)]
#[convert(try_from(Large), try_into(Tiny))]
pub struct Medium {
    pub value: u16,
}
