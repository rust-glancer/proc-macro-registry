use std::time::Duration;
use traitful::{extend, seal};

#[seal(u8, u16)]
pub trait Counter: Copy + core::fmt::Debug {
    fn count(self) -> u32;
}

impl Counter for u8 {
    fn count(self) -> u32 {
        self.into()
    }
}

impl Counter for u16 {
    fn count(self) -> u32 {
        self.into()
    }
}

#[extend(Duration)]
pub trait DurationExt: Copy + core::fmt::Debug {
    fn secs(&self) -> f64 {
        self.as_secs_f64()
    }
}

pub fn witness() -> (u32, f64) {
    (3u8.count(), Duration::from_secs(2).secs())
}
