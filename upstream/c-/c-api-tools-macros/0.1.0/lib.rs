use c_api_tools_macros::cfuncs;

#[cfuncs(name = "mesh", create, free, unwrap)]
pub struct Mesh;

pub fn accessor(mesh: &Mesh) -> &Box<dyn std::any::Any> {
    mesh.inner()
}
