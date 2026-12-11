use fixed_map::{Key, Map, Set};

#[derive(Clone, Copy, Key)]
pub enum Axis {
    X,
    Y,
    Z,
}

#[derive(Clone, Copy, Key)]
#[key(bitset)]
pub enum Axes {
    X,
    Y,
}

pub fn map() -> Map<Axis, u64> {
    let mut map = Map::new();
    map.insert(Axis::X, 20);
    map
}

pub fn as_raw(set: &Set<Axes>) -> u8 {
    set.as_raw()
}
