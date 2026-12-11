use bevy_interleave::prelude::{Planar, ReflectInterleaved};

#[derive(Clone, Debug, Default, PartialEq, Planar, ReflectInterleaved)]
pub struct Sample {
    pub index: u32,
    pub weight: f32,
}

pub fn planes() -> PlanarSample {
    PlanarSample::from_interleaved(Vec::new())
}
