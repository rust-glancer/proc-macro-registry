#[mry::mry]
pub struct Counter {
    pub value: u32,
    pub label: String,
}

pub fn ordinary() -> Counter {
    mry::new!(Counter)
}

pub fn unique_counter(value: u32, label: String) -> Counter {
    mry::unique!(Counter { value, label })
}

#[mry::mry]
fn inspect() -> u32 {
    3
}

#[mry::lock(inspect)]
pub fn locked_inspection() -> u32 {
    inspect()
}

#[cfg(debug_assertions)]
pub fn inspect_mock() -> mry::MockLocator<(), u32, u32, mry::Behavior0<(), u32>> {
    mock_inspect()
}
