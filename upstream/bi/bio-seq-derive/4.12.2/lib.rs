use bio_seq::prelude::*;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Codec)]
#[repr(u8)]
#[bits(4)]
pub enum Alphabet {
    A = 0,
    #[display('!')]
    #[alt(3)]
    Other = 1,
}

pub fn dna_sample() -> &'static SeqSlice<Dna> {
    dna!("ACGT")
}

pub fn iupac_sample() -> &'static SeqSlice<Iupac> {
    iupac!("ACGN")
}
