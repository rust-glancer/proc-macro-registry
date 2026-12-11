#[automock::mock]
pub trait Reader {
    fn read(&self, count: u32) -> u8;
}

#[automock::mock]
pub fn count() -> usize {
    3
}
