use specialized_dispatch::specialized_dispatch;

pub fn convert(source: u8) -> u32 {
    specialized_dispatch!(u8 -> u32, fn(value: u8) => u32::from(value), source)
}
