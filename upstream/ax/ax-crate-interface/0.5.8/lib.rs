use ax_crate_interface::{call_interface, def_interface, impl_interface};

#[def_interface(namespace = System, gen_caller)]
pub trait Clock {
    fn ticks(id: u32) -> u64;
}

struct Provider;

#[impl_interface(namespace = System)]
impl Clock for Provider {
    fn ticks(id: u32) -> u64 {
        u64::from(id)
    }
}

pub fn check(id: u32) -> u64 {
    ticks(id) + call_interface!(namespace = System, Clock::ticks, id)
}
