use trait_ffi::{call_interface, def_extern_trait, impl_extern_trait};

#[def_extern_trait(module = "clock")]
pub trait Clock {
    fn ticks(source: u64) -> u64;
}

struct Provider;

#[impl_extern_trait]
impl Clock for Provider {
    fn ticks(source: u64) -> u64 {
        source + 1
    }
}

pub fn current(source: u64) -> u64 {
    call_interface!(Clock::ticks, source)
}
