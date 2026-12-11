#[vtable_rs::vtable]
pub trait Surface {
    fn read(&self, key: u32) -> u32;
}

pub struct Sample;

impl Surface for Sample {
    extern "C" fn read(&self, key: u32) -> u32 {
        key + 1
    }
}
