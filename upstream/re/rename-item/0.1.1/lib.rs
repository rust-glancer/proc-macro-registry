#[rename_item::rename(name = "", prefix = "build_value")]
fn old_value() -> u32 {
    42
}

#[rename_item::rename(name = "second-value", prefix = "_")]
fn display_value() -> u32 {
    7
}

pub fn sum() -> u32 {
    rename_item::renamed!(name = "", case = "snake", prefix = "build_value")()
        + rename_item::renamed!(name = "second-value", case = "snake", prefix = "_")()
}

#[rename_item::rename(name = "", prefix = "Stored")]
pub struct Record<T> {
    pub value: T,
}

#[rename_item::rename(name = "", prefix = "VALUE")]
pub const OLD: u32 = 42;

pub fn stored() -> Stored<u32> {
    Stored { value: VALUE }
}
