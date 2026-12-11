use influxdb2::FromDataPoint;
use influxdb2_derive::WriteDataPoint;

#[derive(Default, FromDataPoint)]
pub struct Entry {
    pub valid: bool,
    pub name: String,
}

#[derive(WriteDataPoint)]
#[measurement = "temperature"]
pub struct Sensor {
    #[influxdb(tag)]
    pub site: String,
    pub reading: f64,
    #[influxdb(timestamp)]
    pub time: i64,
}

pub mod tuple_protocol {
    use influxdb2::writable::{KeyWritable, ValueWritable};
    use influxdb2_derive::{impl_tuple_fields, impl_tuple_tags};

    pub trait TagsWritable {
        fn encode_tags(&self) -> String;
    }

    pub trait FieldsWritable {
        fn encode_fields(&self) -> String;
    }

    impl_tuple_tags!((K, V));
    impl_tuple_fields!((K, V));
}
