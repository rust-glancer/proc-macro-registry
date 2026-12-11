#[crustrace::instrument(level = "debug", name = "render", ret)]
pub fn render(value: u32) -> u32 {
    value + 1
}
