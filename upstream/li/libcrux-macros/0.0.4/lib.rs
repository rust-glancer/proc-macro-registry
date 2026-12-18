use libcrux_macros::{ml_dsa_parameter_sets, trace_span, unroll_for};

extern crate self as libcrux_test_utils;

pub mod tracing {
    pub trait Trace {
        fn emit_span(&self, label: &str);
    }
}

pub struct Counter;

impl tracing::Trace for Counter {
    fn emit_span(&self, _: &str) {}
}

#[trace_span("example", trace)]
pub fn count(trace: &Counter) -> u32 {
    let mut total = 0;
    unroll_for!(2, "index", 3, 4, total += index);
    total
}

pub mod constants {
    pub mod standard {
        pub const SIGNING_KEY_SIZE: usize = 1;
        pub const VERIFICATION_KEY_SIZE: usize = 2;
        pub const SIGNATURE_SIZE: usize = 3;
    }

    pub use standard as ml_dsa_44;
    pub use standard as ml_dsa_65;
    pub use standard as ml_dsa_87;
}

pub struct MLDSASigningKey<const N: usize>([u8; N]);
pub struct MLDSAVerificationKey<const N: usize>([u8; N]);
pub struct MLDSAKeyPair<const V: usize, const S: usize>([u8; V], [u8; S]);
pub struct MLDSASignature<const N: usize>([u8; N]);

#[ml_dsa_parameter_sets(44, 65, 87)]
pub mod implementation {
    use super::*;
}
