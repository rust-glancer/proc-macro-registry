#[cfg(target_arch = "x86_64")]
mod examples {
    #[curve25519_dalek_derive::unsafe_target_feature("sse2")]
    pub fn sum(x: u32, y: u32) -> u32 {
        x + y
    }

    #[curve25519_dalek_derive::unsafe_target_feature("sse2")]
    pub unsafe fn raw(value: u32) -> u32 {
        value + 1
    }

    #[curve25519_dalek_derive::unsafe_target_feature_specialize("sse2")]
    pub mod specialized {
        pub fn zero() -> u32 {
            0
        }
    }
}
