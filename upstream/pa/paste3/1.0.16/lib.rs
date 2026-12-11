paste3::paste! {
    pub fn [<make_ record>]() -> u32 {
        3
    }
}

paste3::item! {
    const [<Q R S T>]: &str = "success";
}

pub fn len() -> usize {
    paste3::expr!([<Q R S T>].len())
}
