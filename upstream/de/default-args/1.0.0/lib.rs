use default_args::default_args;

default_args! {
    pub fn repeat(name: &str, count: usize = 2) -> String {
        name.repeat(count)
    }
}

default_args! {
    fn select(index: u8 = 1) -> u8 {
        index
    }
}

default_args! {
    fn sum(a: u8, b: u8) -> u8 {
        a + b
    }
}

pub fn examples() -> (String, String, String, u8, u8) {
    (
        repeat!("hi"),
        repeat!("hi", 3),
        repeat!("hi", count = 4),
        select!(),
        sum!(1, 2),
    )
}
