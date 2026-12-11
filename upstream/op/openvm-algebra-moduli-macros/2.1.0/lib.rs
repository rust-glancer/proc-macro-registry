use openvm_algebra_guest::IntMod;
use openvm_algebra_moduli_macros::{moduli_declare, moduli_init};

moduli_declare! {
    WidePrime { modulus = "0x1a0111ea397fe69a4b1ba7b6434bacd764774b84f38512bf6730d2a0f6b0f6241eabfffeb153ffffb9feffffffffaaab" },
    NarrowPrime { modulus = "21888242871839275222246405745257275088696311157297823662689037894645226208583" },
}

moduli_init! {
    "0x1a0111ea397fe69a4b1ba7b6434bacd764774b84f38512bf6730d2a0f6b0f6241eabfffeb153ffffb9feffffffffaaab",
    "21888242871839275222246405745257275088696311157297823662689037894645226208583",
}

pub const WIDE: WidePrime = WidePrime::from_const_bytes([0; 48]);
pub const NARROW: NarrowPrime = NarrowPrime::from_const_bytes([0; 32]);

pub fn normalize(wide: WidePrime) -> [u8; 48] {
    wide.to_be_bytes()
}
