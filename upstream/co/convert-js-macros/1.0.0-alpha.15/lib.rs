use convert_js::ToJs;

#[derive(ToJs)]
pub struct Object<T> {
    pub name: String,
    #[convert_js(rename = "count")]
    pub length: T,
}

#[derive(ToJs)]
pub struct Number(pub u32);

#[derive(ToJs)]
#[convert_js(new_type_as_tuple)]
pub struct Single(pub u32);

#[derive(ToJs)]
pub struct Pair(pub u32, pub bool);

#[derive(ToJs)]
#[convert_js(union)]
pub enum Value {
    #[convert_js(rename = "none")]
    Empty,
    Number(u32),
    Pair(bool, u32),
    Object {
        value: bool,
    },
}
