use overf::{checked, overflowing, propagating, saturating, wrapping};

pub fn operations(count: u32, offset: i32) -> (u32, u32, u32, i32) {
    let first = checked!(count + 1u32);
    let second = overflowing!(count - 1u32);
    saturating! { let third = count * 2u32; }
    let fourth = wrapping!(-offset);
    (first, second, third, fourth)
}

pub fn divide(count: u32, denominator: u32) -> Option<u32> {
    Some(propagating!(count / denominator))
}
