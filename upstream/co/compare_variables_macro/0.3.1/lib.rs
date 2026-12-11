use compare_variables::{Comparison, compare_variables};

pub fn compare(value: u32, limit: u32) -> Result<Comparison<u32>, Comparison<u32>> {
    compare_variables!(value >= limit)
}

pub fn in_range(counter: u32) -> Result<Comparison<u32>, Comparison<u32>> {
    compare_variables!(1u32 < counter as count <= 10u32)
}

pub fn different(left: (u32,), right: (u32, u32)) -> bool {
    compare_variables!(left.0 != right.1).is_ok()
}
