use etchdb::{Replayable, Transactable};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Default, Replayable, Transactable)]
pub struct State {
    #[etch(collection = 1)]
    users: BTreeMap<String, String>,
    #[etch(collection = 2, version = 2)]
    jobs: HashMap<u64, String>,
}

pub fn read_state(state: &State) -> StateTx<'_> {
    state.begin_tx()
}
