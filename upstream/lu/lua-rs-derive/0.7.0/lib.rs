use lua_rs_derive::{lua_methods, LuaUserData};

#[derive(LuaUserData)]
pub struct Record {
    pub id: i64,
    #[lua(field, readonly, name = "label")]
    name: String,
    #[lua(skip)]
    pub hidden: i64,
}

#[derive(LuaUserData)]
#[lua(methods)]
pub struct Counter(i64);

#[lua_methods]
impl Counter {
    pub fn current(&self) -> i64 {
        self.0
    }

    pub fn set(&mut self, value: i64) {
        self.0 = value;
    }
}
