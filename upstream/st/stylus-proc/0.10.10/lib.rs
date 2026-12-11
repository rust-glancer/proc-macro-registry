use stylus_sdk::storage::{Erase, StorageU64};

#[derive(stylus_proc::Erase)]
pub struct Counter {
    count: StorageU64,
}

pub fn clear(counter: &mut Counter) {
    counter.erase();
}
