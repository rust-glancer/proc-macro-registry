use lotussim_bindgen_macros::lotus_bindgen;

#[lotus_bindgen]
pub extern "C" fn count(value: u32) -> u32 {
    value + 1
}

pub fn witness() -> extern "C" fn(u32) -> u32 {
    count
}
