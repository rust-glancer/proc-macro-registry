use paste_complete::paste;

paste! {
    pub const [<MAX_ COUNT>]: usize = 4;
}

paste! {
    pub fn [<get_ count>](_count: usize) -> usize {
        MAX_COUNT
    }
}

paste! {
    pub fn [<get_ result_ value>]() -> usize {
        MAX_COUNT
    }
}
