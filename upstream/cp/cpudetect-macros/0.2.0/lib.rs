#[cfg(target_arch = "x86_64")]
#[cpudetect_macros::target_family("x86_64")]
pub unsafe fn optimized() {}

#[cfg(target_arch = "x86_64")]
#[cpudetect_macros::target_family(name = "x86_64_v2")]
pub unsafe fn v2() {}
