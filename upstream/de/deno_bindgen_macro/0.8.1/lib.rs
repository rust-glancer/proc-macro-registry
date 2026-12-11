use deno_bindgen::deno_bindgen;

#[deno_bindgen(non_blocking)]
pub fn scale(value: u32, amount: u32) -> u32 {
    value * amount
}

#[deno_bindgen]
pub fn normalize(value: &str) -> String {
    value.trim().to_owned()
}

#[deno_bindgen]
pub fn reset(value: &mut [u8]) {
    value.fill(0);
}

#[deno_bindgen]
pub struct Entry {
    pub name: String,
}

pub fn witness() -> (
    extern "C" fn(u32, u32) -> u32,
    extern "C" fn(*const u8, usize) -> *const u8,
    extern "C" fn(*mut u8, usize),
) {
    (scale, normalize, reset)
}
