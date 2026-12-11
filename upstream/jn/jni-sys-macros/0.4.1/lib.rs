#[jni_sys_macros::jni_to_union]
pub struct Table {
    pub initial: unsafe extern "C" fn() -> u32,
    #[jni_added("1.2")]
    pub added: unsafe extern "C" fn() -> u32,
}

pub fn newer(value: Table_1_2) -> Table {
    Table { v1_2: value }
}
