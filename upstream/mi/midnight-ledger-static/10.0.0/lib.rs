pub const STATIC_VERSION: &str = midnight_ledger_static::version!();

pub fn default_version() -> &'static str {
    STATIC_VERSION
}
