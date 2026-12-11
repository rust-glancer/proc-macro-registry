use fast_concat_macro::fast_concat;

pub const BOTH: &str = fast_concat!("a", "b");

pub fn label(id: &str, suffix: &str) -> String {
    fast_concat!("object:", id, suffix)
}

const ROOT: &str = "object:";
const END: &str = "_end";

pub const STATIC: &str = fast_concat!(const ROOT, const END);

pub fn prefixed(name: &str) -> String {
    fast_concat!(const ROOT, name)
}
