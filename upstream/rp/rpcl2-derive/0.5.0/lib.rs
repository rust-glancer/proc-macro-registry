use ros_pointcloud2::{prelude::PointConvertible, IPoint};

#[repr(C)]
#[derive(Clone, Copy, Default, PointConvertible)]
pub struct Sample {
    pub x: f32,
    #[ros(rename("intensity"))]
    pub value: f32,
    pub label: u16,
}

pub fn convert(point: Sample) -> Sample {
    let packed: IPoint<3> = point.into();
    packed.into()
}
