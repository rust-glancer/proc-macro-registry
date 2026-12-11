use mlua::{FromLua, Lua, UserData, Value};

#[derive(Clone, FromLua, UserData)]
pub struct Example {
    #[lua(get, name = "heading")]
    pub title: String,
    #[lua(skip)]
    pub secret: String,
}

#[mlua::userdata_impl]
impl Example {
    #[lua(name = "titleLength", infallible)]
    pub fn title_len(&self) -> usize {
        self.title.len()
    }
}

pub fn userdata(lua: &Lua, value: Example) -> mlua::Result<Example> {
    let _: usize = value.title_len();
    Example::from_lua(Value::UserData(lua.create_userdata(value)?), lua)
}

pub fn run_chunk(lua: &Lua) -> mlua::Result<i32> {
    lua.load(mlua::chunk! { return 42 }).eval::<i32>()
}

#[mlua::lua_module(skip_memory_check)]
fn demo(_: &Lua) -> mlua::Result<i32> {
    Ok(42)
}

#[mlua::lua_module(name = "custom")]
fn renamed(_: &Lua) -> mlua::Result<i32> {
    Ok(7)
}
