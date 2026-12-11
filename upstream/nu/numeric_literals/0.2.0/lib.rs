use numeric_literals::{replace_float_literals, replace_int_literals, replace_numeric_literals};

fn promote(value: i32) -> i64 {
    i64::from(value)
}

#[replace_numeric_literals(promote(literal), visit_macros = false)]
pub fn offset() -> i64 {
    1
}

#[replace_float_literals(T::from(literal))]
pub fn ratio<T: From<f64>>() -> T {
    0.5
}

#[replace_int_literals(literal as i64)]
pub const LIMIT: i64 = 512;
