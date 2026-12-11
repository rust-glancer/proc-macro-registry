use wasmedge_bindgen_macro::wasmedge_bindgen;

#[wasmedge_bindgen]
pub fn greet(name: String) -> String {
    format!("Hi {name}")
}

pub fn witness() -> unsafe extern "C" fn(*mut u32, i32) -> i32 {
    greet
}
