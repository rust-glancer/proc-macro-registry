use influxdb_client::derives::PointSerialize;
use influxdb_client::{PointSerialize, Timestamp};

#[derive(PointSerialize)]
#[point(measurement = "metrics")]
pub struct Sample {
    #[point(tag = "host")]
    pub source: String,
    #[point(field)]
    pub value: f64,
    #[point(timestamp)]
    pub collected_at: Timestamp,
}

pub fn line(sample: &Sample, timestamp: Option<Timestamp>) -> String {
    sample.serialize_with_timestamp(timestamp)
}
