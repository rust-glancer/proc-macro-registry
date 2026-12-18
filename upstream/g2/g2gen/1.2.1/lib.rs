use g2p::{g2p, GaloisField};

g2p!(GF16, 4, modulus: 0b1_0011);
g2p!(GF256, 8, modulus: 0b1_0001_1101);

pub fn multiply(left: u8, right: u8) -> GF16 {
    GF16::from(left) * GF16::from(right)
}

pub fn generator() -> GF256 {
    GF256::GENERATOR
}
