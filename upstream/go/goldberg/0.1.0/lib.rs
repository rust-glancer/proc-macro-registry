pub fn number() -> u32 {
    goldberg::goldberg_int!(12u32)
}

pub fn label() -> String {
    String::from(goldberg::goldberg_string!("hello"))
}

pub const TEXT: &str = goldberg::goldberg_stringify!({
    let value: u32 = 2;
    value
});

pub fn block() -> u32 {
    goldberg::goldberg_stmts!({
        let number: u32 = 2;
        number + 1
    })
}
