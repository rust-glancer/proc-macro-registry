pub const LABEL: &str = eager2::concat!("part", 4, "-end");
pub const NAME: &str = eager2::stringify!(Variant);
pub const SELECTED: u32 = eager2::eager_if!([true] { 10 } { 20 });
