use list_comprehension_macro::{comp, i_comp};

pub fn evens() -> Vec<u32> {
    comp!(value * 2 for value in 0..8 if value % 2 == 0)
}

pub fn lazy_evens() -> impl Iterator<Item = u32> {
    i_comp!(value * 2 for value in (0..8) if value % 2 == 0)
}

pub fn pairs() -> Vec<(u8, u8)> {
    list_comprehension_macro::comp!((outer, inner) for outer in 1..3 for inner in 0..outer if inner > 0)
}
