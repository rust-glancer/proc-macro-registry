use env_loader_convert::convert;

// The macro uses an unqualified Value type, which env-loader supplies internally.
pub enum Value {
    Int,
    Str,
    Long,
    Bool,
}

pub fn variables() -> [(&'static str, Value, String); 4] {
    convert! {
        APP_PORT: int => min(1000) max(2000),
        APP_HOST: str => notEmpty,
        APP_TIMEOUT: i64,
        APP_VERBOSE: bool => optional
    }
}
