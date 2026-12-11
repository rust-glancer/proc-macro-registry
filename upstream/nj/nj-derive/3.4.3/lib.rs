use node_bindgen::node_bindgen;

#[node_bindgen]
#[derive(Clone)]
pub struct Record {
    pub count: i32,
}

#[node_bindgen(name = "doubleValue")]
fn double(x: i32) -> i32 {
    x * 2
}

pub fn convert(value: Record, env: &node_bindgen::core::val::JsEnv) {
    use node_bindgen::core::TryIntoJs;
    let _ = value.try_to_js(env);
}
