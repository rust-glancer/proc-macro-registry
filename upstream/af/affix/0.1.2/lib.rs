use affix::paste;

pub struct Meter {
    pub count: u32,
}

paste! {
    impl Meter {
        pub fn [<get_ count>](&self) -> u32 {
            self.count
        }
    }
}

paste! {
    const [<Q R S T>]: &str = "success";
}

pub fn length() -> usize {
    paste! { [<Q R S T>].len() }
}

paste! {
    pub const [<CHANNEL_ "READY">]: u32 = 1;
}

paste! {
    pub const [<CHANNEL_ 7>]: u32 = 7;
}

pub fn channel() -> u32 {
    paste!([<CHANNEL_ 7>]) + CHANNEL_READY
}
