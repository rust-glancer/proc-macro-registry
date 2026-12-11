#[swole::bench]
fn count() -> u32 {
    3
}

#[swole::bench(args = [2u32, 4])]
fn double(value: u32) -> u32 {
    value * 2
}
