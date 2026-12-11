use qlora_paste::paste;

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
    pub const [<PORT_ 1>]: u32 = 1;
}

pub fn port() -> u32 {
    paste! { [<PORT_ 1>] }
}
