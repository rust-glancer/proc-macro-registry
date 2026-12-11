use place_macro::{head, identifier, identity, ignore, last, place, reverse, start, tail};

ignore!(
    struct Hidden;
);
identity!(
    pub const EXPOSED: usize = 4;
);

place! {
    pub fn __identifier__(generated "_value")() -> usize {
        4
    }
}

pub fn selected() -> (i32, i32, i32, i32, i32) {
    (
        head!(5 + 3),
        tail!(-5),
        start!(5 + 3 +),
        last!(5 + 3),
        reverse!(5 - 3),
    )
}

pub fn combined() -> i32 {
    let combined_name = 5;
    identifier!(combined "_name")
}

pub const STRINGS: (&str, &str, &str, &str) = (
    place_macro::string!("hello" + , ", " {(agent)} ' ' 0x2F),
    place_macro::stringify!(left + right),
    place_macro::replace_newline!("", "-"),
    place_macro::str_replace!("hello runtime replace", "runtime", "compile-time"),
);
