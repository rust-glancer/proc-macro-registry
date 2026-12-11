trace::init_depth_var!();

#[trace::trace(enable(key, value), prefix_enter = ">", pretty)]
pub fn set(key: String, value: String) -> (String, String) {
    (key, value)
}

#[trace::trace(disable(key))]
pub fn show(key: String) -> String {
    key
}
