use std::time::{Duration, SystemTime};

use lits::{bytes, datetime, duration};

pub const BUFFER_SIZE: u64 = bytes!("1 kiB");
pub const RETRY_INTERVAL: Duration = duration!("2s" / 20);

pub fn epoch_offset() -> SystemTime {
    datetime!("2000-01-01T00:00:00Z")
}
