//! Public bindings expose table rows, reducer metadata, and environment enum values.

#[spacetimedb::table(accessor = records)]
pub struct Record {
    #[primary_key]
    pub id: u64,
    pub enabled: bool,
}

#[spacetimedb::reducer]
pub fn set_flag(_context: &spacetimedb::ReducerContext, _enabled: bool) {}

#[derive(Debug, PartialEq, spacetimedb::SpacetimeType, spacetimedb::EnvironmentValue)]
pub enum Mode {
    #[env(value = "active")]
    Enabled,
    Idle,
}

#[derive(spacetimedb_lib::ser::Serialize, spacetimedb_lib::de::Deserialize)]
pub struct Coordinate(u32);

#[test]
fn exposed_traits_retain_the_declared_types() {
    use spacetimedb::rt::{EnvironmentValue, FnInfo};

    fn check_row<T: spacetimedb::Table<Row = Record>>() {}
    check_row::<records__TableHandle>();
    assert_eq!(<set_flag as FnInfo>::NAME, "set_flag");
    assert_eq!(
        Mode::from_environment(Some("active".into()), "MODE"),
        Mode::Enabled
    );
    assert_eq!(
        spacetimedb_lib::bsatn::to_vec(&Mode::Idle).unwrap(),
        vec![1]
    );
}

pub const TIMEOUT: core::time::Duration = spacetimedb::duration!("2s 50ms");
