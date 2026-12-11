use dodo_bindgen::typescript;

pub extern "C" fn lookup(value: u32) -> u32 {
    value
}

typescript!(
    id = tools,
    runtime,
    code = "export const tools = 1;",
    fn lookup(value: u32) -> u32
);
