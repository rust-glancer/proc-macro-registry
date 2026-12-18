use aristo::instrument::{Inspect, expose_pub};

#[derive(Inspect)]
pub struct Store {
    #[inspect]
    data: Vec<u8>,
    #[inspect(ret = Vec<u8>, with = snapshot)]
    wide: Vec<u16>,
}

fn snapshot(values: &Vec<u16>) -> Vec<u8> {
    values.iter().map(|value| *value as u8).collect()
}

#[expose_pub(as = "show")]
pub(crate) fn display(value: u32) -> u32 {
    value
}

impl Store {
    #[expose_pub(as = "touch")]
    pub(crate) fn mark(&mut self, value: u8) {
        self.data.push(value);
    }
}

#[expose_pub]
pub(crate) type Snapshot = Vec<u8>;

pub fn use_accessors(store: &mut Store) -> Snapshot {
    store.touch(show(1) as u8);
    store.inspect_wide()
}

pub fn observe_then_decide() -> aristo::instrument::Decision {
    aristo::instrument::yield_point!("before_commit");
    aristo::instrument::fault_point!("before_commit")
}
