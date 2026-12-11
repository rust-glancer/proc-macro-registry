mod vertex {
    vulkano_shaders::shader! {
        ty: "vertex",
        src: r"
            #version 450
            void main() {
                gl_Position = vec4(0.0, 0.0, 0.0, 1.0);
            }
        ",
    }
}

pub use vertex::load;
