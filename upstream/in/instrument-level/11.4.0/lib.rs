use instrument_level::{
    instrument_debug, instrument_error, instrument_info, instrument_trace, instrument_warn,
};

#[instrument_trace]
pub fn traced(value: u32) -> u32 {
    value + 1
}

#[instrument_debug(skip(value))]
pub async fn debugged(value: u32) -> u32 {
    value + 1
}

#[instrument_info]
pub fn info(value: u32) -> u32 {
    value + 1
}

#[instrument_warn(name = "save")]
pub fn warned() {}

#[instrument_error]
pub async fn logged() {}
