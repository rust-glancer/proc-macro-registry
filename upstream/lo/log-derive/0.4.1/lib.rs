use log_derive::{logfn, logfn_inputs};

#[logfn(INFO, fmt = "read: {:?}")]
pub fn read(value: u32) -> Result<u32, &'static str> {
    if value > 0 {
        Ok(value)
    } else {
        Err("zero")
    }
}

#[logfn_inputs(TRACE, fmt = "{:?}: {:?}")]
pub fn check(label: &str, value: u32) -> bool {
    !label.is_empty() && value > 0
}

#[logfn_inputs(INFO)]
pub fn label(key: &str, value: u32) -> String {
    format!("{key}: {value}")
}

#[logfn(DEBUG, fmt = "{:?}")]
pub async fn load() -> Result<u32, &'static str> {
    Ok(1)
}
