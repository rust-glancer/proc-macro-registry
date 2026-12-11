#[derive(soa_rs::Soars, soa_rs::SoaClone)]
#[soa_array]
pub struct Vertex {
    #[align(16)]
    pub position: [f32; 2],
    pub flags: u32,
}

pub fn create(records: [Vertex; 1]) -> VertexArray<1> {
    VertexArray::from_array(records)
}
