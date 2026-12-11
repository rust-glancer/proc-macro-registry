use unique_paste::paste;

paste! {
    pub const [<Q R S T>]: &str = "success!";
}

pub fn length() -> usize {
    paste! { [<Q R S T>].len() }
}
