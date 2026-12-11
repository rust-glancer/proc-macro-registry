use openraft_macros::{VariantName, since};

#[derive(Clone, Copy, VariantName)]
#[variant_name(prefix = "SM::")]
pub enum StateName {
    Build,
    Apply,
}

#[derive(Clone, Copy, VariantName)]
pub enum Name {
    Vote,
    State(StateName),
    Reply,
}

const _: () = assert!(Name::COUNT == 4);

pub fn names() -> &'static [Name] {
    Name::ALL
}

pub fn describe(value: Name) -> (usize, &'static str, String) {
    (value.index(), value.as_str(), value.to_string())
}

#[since(version = "1.0.0", change = "new function")]
pub fn start() -> bool {
    true
}
