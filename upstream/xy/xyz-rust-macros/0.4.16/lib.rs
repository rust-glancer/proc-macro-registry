#[derive(xyz_rust::XyzArgs)]
pub struct Input {
    pub count: i32,
}

#[derive(xyz_rust::XyzField)]
pub struct Port(pub i32);

#[derive(xyz_rust::XyzOutput)]
pub struct Output {
    #[xyz(name = "label", required)]
    pub name: String,
    #[serde(skip)]
    pub internal: i32,
}
