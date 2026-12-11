pub extern crate gaclen;

pub mod vertex {
    gaclen_shader::shader! {
        ty: "vertex",
        src: r#"#version 450
void main() {
    gl_Position = vec4(0.0, 0.0, 0.0, 1.0);
}"#
    }
}

pub fn load(
    device: &gaclen::graphics::device::Device,
) -> Result<vertex::Shader, gaclen::graphics::vulkano::OomError> {
    vertex::Shader::load(device)
}
