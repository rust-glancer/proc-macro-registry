use aprender_gemm_codegen::{avx512_microkernel, avx512_microkernel_broadcast_b};

avx512_microkernel!(mr = 8, nr = 32);
avx512_microkernel_broadcast_b!(mr = 64, nr = 6);

#[cfg(target_arch = "x86_64")]
pub type Kernel = unsafe fn(usize, *const f32, *const f32, *mut f32, usize);

#[cfg(target_arch = "x86_64")]
pub const ROW_MAJOR: Kernel = microkernel_8x32_avx512_gen;

#[cfg(target_arch = "x86_64")]
pub const BROADCAST_B: Kernel = microkernel_64x6_avx512_bcast_b;
