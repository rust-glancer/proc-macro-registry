use paste::paste;

paste! {
    #[inline]
    pub fn [<get_ value>](value: u32) -> u32 {
        value
    }
}

paste! {
    pub const [<DMA _UART _RX _ID>]: u32 = 42;
}

paste! {
    #[derive(Clone)]
    pub struct [<Row Data>] {
        pub count: u32,
    }
}

pub fn read() -> u32 {
    paste! { [<get_ value>](7) }
}

paste! {
    impl RowData {
        pub fn [<get_ count>](&self) -> u32 {
            self.count
        }
    }
}

paste! {
    pub const [<CHANNEL_ "READY">]: u32 = 1;
}

paste! {
    pub const [<CHANNEL_ 2>]: u32 = 2;
}

paste! {
    pub fn [<first_ channel>]() -> u32 {
        CHANNEL_READY
    }

    pub fn [<second_ channel>]() -> u32 {
        paste! { [<CHANNEL_ 2>] }
    }
}
