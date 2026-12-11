use postfix_macros_impl::postfix_macros;

pub fn matches(counter: u32) -> bool {
    postfix_macros!((counter + 1).matches!(2 | 3))
}

pub fn distinguish() {
    postfix_macros! {
        "left".assert_ne!("right");
    }
}
