pub const REGEX: &str = pomsky_macro::pomsky! {
    let number = '-'? [digit]+;
    number
};

pub const PCRE: &str = pomsky_macro::pomsky! {
    #flavor = Pcre
    "hello"
};
