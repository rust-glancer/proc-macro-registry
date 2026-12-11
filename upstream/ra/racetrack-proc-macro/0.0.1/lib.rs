use racetrack::{track_with, Tracker};
use std::sync::{Arc, LazyLock};

static TRACKER: LazyLock<Arc<Tracker>> = LazyLock::new(Tracker::new);

#[track_with(TRACKER, namespace = "example")]
pub fn plus(number: u16) -> u16 {
    number + 1
}
