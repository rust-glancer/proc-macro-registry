#[loosen::loose]
pub fn add(left: u32, right: u32) -> u32 {
    left + right
}

#[loosen::loose]
pub fn identity<T>(value: T) -> T {
    value
}

pub fn example() -> u32 {
    add_loose((1, 2)) + identity_loose((3,))
}
