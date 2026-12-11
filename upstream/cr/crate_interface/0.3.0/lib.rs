use crate_interface::{call_interface, def_interface, impl_interface};

mod clock {
    use super::{def_interface, impl_interface};

    #[def_interface(namespace = Kernel, gen_caller)]
    pub trait Clock {
        fn now() -> u32;
        fn advance(ticks: u32);
    }

    struct Hardware;

    #[impl_interface(namespace = Kernel)]
    impl Clock for Hardware {
        fn now() -> u32 {
            42
        }

        fn advance(ticks: u32) {
            assert!(ticks > 0);
        }
    }
}

pub fn witness() -> u32 {
    call_interface!(namespace = Kernel, clock::Clock::advance, 2);
    let result: u32 = call_interface!(namespace = Kernel, clock::Clock::now());
    result + clock::now()
}
