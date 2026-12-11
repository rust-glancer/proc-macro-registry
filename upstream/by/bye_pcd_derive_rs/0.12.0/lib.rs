#[derive(bye_pcd_derive_rs::PcdDeserialize, bye_pcd_derive_rs::PcdSerialize)]
pub struct Point {
    #[pcd(rename = "position")]
    pub coordinates: [f32; 3],
    pub label: u8,
}
