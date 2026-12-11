use trustfall::provider::{TrustfallEnumVertex, Typename};

#[derive(TrustfallEnumVertex)]
pub enum Vertex {
    User(String),
    #[trustfall(skip_conversion)]
    Missing,
}

#[derive(Typename)]
pub enum Status {
    Ready,
    Failed,
}

pub fn type_name(vertex: &Vertex) -> &'static str {
    vertex.typename()
}

pub fn vertex_user(vertex: &Vertex) -> Option<&String> {
    vertex.as_user()
}
