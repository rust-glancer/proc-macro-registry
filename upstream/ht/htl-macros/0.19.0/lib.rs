use htl::{TealRecord, host_module};

#[derive(TealRecord)]
pub struct Entry {
    pub count: i64,
}

pub struct Api;

#[host_module(name = "api")]
impl Api {
    pub fn count(&self) -> i64 {
        12
    }
}

pub fn preload(lua: &htl::Htl) -> htl::mlua::Result<()> {
    Entry::htl_preload(lua)?;
    Api.htl_preload(lua)
}
