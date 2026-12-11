use const_tweaker::tweak;

#[tweak(min = 1, max = 20, step = 2)]
const LENGTH: u32 = 5;

#[tweak]
const TITLE: &str = "Status";

pub fn current() -> (u32, &'static str) {
    (LENGTH.into(), TITLE.get())
}
