use pcd_rs::{PcdDeserialize, PcdSerialize};

#[derive(PcdDeserialize, PcdSerialize)]
pub struct Point {
    #[pcd(rename = "latitude")]
    pub x: f32,
    pub rgb: [u8; 3],
}

#[derive(PcdDeserialize)]
pub struct Input {
    #[pcd(ignore)]
    pub intensity: u16,
    pub xyz: Vec<f32>,
}
