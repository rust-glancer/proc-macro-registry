use influxdb::{InfluxDbWriteable as ToWriteQuery, Timestamp};

#[derive(ToWriteQuery)]
pub struct Reading {
    #[influxdb(time)]
    pub observed_at: Timestamp,
    pub amount: i32,
    #[influxdb(tag)]
    pub sensor: String,
    #[influxdb(ignore)]
    pub cached: u8,
}

#[test]
fn a_public_derive_alias_builds_the_expected_write_query() {
    use influxdb::Query;

    let reading = Reading {
        observed_at: Timestamp::Seconds(1),
        amount: 4,
        sensor: "A".into(),
        cached: 8,
    };
    let query = reading.try_into_query("sample").unwrap().build().unwrap();
    assert_eq!(query.get(), "sample,sensor=A amount=4i 1000000000");
}
