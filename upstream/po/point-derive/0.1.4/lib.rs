use point_derive::{IntoChildPoint, IntoPoint};

pub struct TsPoint;

pub enum TsValue {
    Long(u64),
    String(String),
}

impl TsPoint {
    fn new(_: &str, _: bool) -> Self {
        Self
    }

    fn add_tag(&mut self, _: &str, _: TsValue) {}
    fn add_field(&mut self, _: &str, _: TsValue) {}
}

pub trait IntoPoint {
    fn into_point(&self, name: Option<&str>, is_time_series: bool) -> Vec<TsPoint>;
}

pub trait ChildPoint {
    fn sub_point(&self, point: &mut TsPoint);
}

#[derive(IntoPoint, IntoChildPoint)]
pub struct Sample {
    pub name: String,
    pub load: u64,
}
