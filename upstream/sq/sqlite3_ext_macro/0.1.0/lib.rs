use sqlite3_ext::{Connection, Extension, Result};
use sqlite3_ext_macro::sqlite3_ext_init;

#[sqlite3_ext_init(export = custom_init)]
pub fn initialize(_db: &Connection) -> Result<()> {
    Ok(())
}

pub fn extension() -> &'static Extension {
    &initialize
}
