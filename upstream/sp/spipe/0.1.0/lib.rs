fn add(left: u32, right: u32) -> u32 {
    left + right
}

fn double(value: u32) -> u32 {
    2 * value
}

pub fn total() -> u32 {
    spipe::spipe!(2 => add(3) => double)
}
