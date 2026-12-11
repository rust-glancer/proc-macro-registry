use std::collections::{HashMap, HashSet};

use small_iter_fields::{HashFields, IterFields, LenFields};

#[derive(IterFields, LenFields, HashFields, Hash, PartialEq, Eq)]
pub enum Stage {
    Start = 1,
    Middle = 8,
    End,
}

#[derive(LenFields)]
pub enum Payload {
    Data(String),
    Finished,
}

pub fn tables() -> (HashMap<Stage, String>, HashSet<Stage>, usize) {
    (
        Stage::to_hashmap(String::new()),
        Stage::to_hashset(),
        Payload::len(),
    )
}
