#[cmod::function]
fn add(left: u32, right: u32) -> anyhow::Result<u32> {
    Ok(left + right)
}

pub fn check(lua: &mlua::Lua) -> mlua::Result<u32> {
    lua_add(lua, (1, 2))
}
