use rustyphoenixcheckstream::{PCheckStream, phoenix_check_stream};
use rustyphoenixcheckstreamderive::PhoenixCheckStream;

#[derive(Debug, PhoenixCheckStream)]
pub struct Measurement {
    pub count: u32,
    pub magnitude: f64,
}

pub fn check(measured: &Measurement, reference: &Measurement) -> Result<bool, String> {
    measured.check_value("measurement", reference)
}
