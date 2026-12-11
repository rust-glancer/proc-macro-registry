use gf256::{crc::crc, gf::gf, lfsr::lfsr, p::p, raid::raid, rs::rs, shamir::shamir};

#[p(u = u32)]
pub type Polynomial;

#[gf(polynomial = 0x11d, generator = 0x2)]
pub type Field;

#[crc(polynomial = 0x11edc6f41)]
pub fn checksum() {}

#[lfsr(polynomial = 0x1002d)]
pub struct Lfsr {}

#[rs(block = 255, data = 223)]
pub mod reed_solomon {}

#[shamir]
pub mod shares {}

#[raid(parity = 3)]
pub mod parity {}

pub fn inspect_types(bytes: &[u8]) -> (u32, u8, u16, u32, usize) {
    (
        Polynomial::new(1).get(),
        Field::GENERATOR.get(),
        Lfsr::new(1).next(8),
        checksum(bytes, 0),
        reed_solomon::ECC_SIZE,
    )
}
