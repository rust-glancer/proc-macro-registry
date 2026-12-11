use minipaste::paste;

paste! {
    const [<Q R S T>]: &str = "success!";
}

paste! {
    pub fn [<make_ record>]() -> u32 { 3 }
}

pub fn record_length() -> usize {
    paste! { [<Q R S T>].len() }
}

minipaste::paste! {
    pub const [<ITEM_ 4>]: u32 = 4;
}

minipaste::paste! {
    pub const [<ITEM_ "COUNT">]: u32 = 7;
}

pub fn count() -> u32 {
    minipaste::paste!([<ITEM_ "COUNT">])
}
