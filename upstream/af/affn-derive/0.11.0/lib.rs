use affn::{DeriveReferenceCenter, DeriveReferenceFrame};

#[derive(Debug, Copy, Clone, DeriveReferenceFrame)]
pub struct PlainFrame;

#[derive(Debug, Copy, Clone, DeriveReferenceFrame)]
#[frame(
    name = "Sample frame",
    polar = "lat",
    azimuth = "lon",
    ellipsoid = "Grs80"
)]
pub struct NamedFrame;

#[derive(Debug, Copy, Clone, DeriveReferenceCenter)]
pub struct Origin;

#[derive(Debug, Copy, Clone, Default, PartialEq)]
pub struct Parameters;

#[derive(Debug, Copy, Clone, DeriveReferenceCenter)]
#[center(name = "moving", params = crate::Parameters, affine = false)]
pub struct MovingCenter;
