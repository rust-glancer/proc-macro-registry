use pastey::paste;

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

pastey::paste! {
    pub const [<CHANNEL_ 2>]: u8 = 2;
}

pub fn literal_piece() -> u8 {
    CHANNEL_2
}
