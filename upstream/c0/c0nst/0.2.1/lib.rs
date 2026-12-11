use c0nst::c0nst;

c0nst! {
    pub c0nst fn double(n: u32) -> u32 {
        n * 2
    }
    pub c0nst fn one() -> u32 {
        1
    }
}

c0nst! {
    pub c0nst fn make<T: [c0nst] Default>() -> T {
        T::default()
    }
}

c0nst! {
    pub c0nst trait Clock {
        fn ticks(&self) -> u32;
    }
}

pub struct System;

c0nst! {
    impl c0nst Clock for System {
        fn ticks(&self) -> u32 {
            3
        }
    }
}

pub fn witness() -> u32 {
    c0nst!(c0nst { double(one()) })
}
