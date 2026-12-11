use sqlite_loadable::prelude::{
    c_char, c_uint, register_entrypoint, sqlite3, sqlite3_api_routines,
};
use sqlite_loadable::Result;
use sqlite_loadable_macros::sqlite_entrypoint;

#[sqlite_entrypoint]
pub fn sqlite3_counter_init(_: *mut sqlite3) -> Result<()> {
    Ok(())
}

pub type Entry =
    unsafe extern "C" fn(*mut sqlite3, *mut *mut c_char, *mut sqlite3_api_routines) -> c_uint;
pub const ENTRY: Entry = sqlite3_counter_init;
