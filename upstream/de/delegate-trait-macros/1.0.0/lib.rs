use delegate_trait::delegate_trait;

#[delegate_trait(VolumeDelegate)]
pub trait Volume {
    fn volume(&self) -> f32;
}

#[delegate_trait(VolumeDelegate + Send + Sync)]
pub struct UnitCube;

impl Volume for UnitCube {
    fn volume(&self) -> f32 {
        1.0
    }
}
