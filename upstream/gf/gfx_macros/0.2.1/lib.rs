extern crate gfx;
extern crate gfx_macros;

use gfx_macros::{ConstantBuffer, VertexData};

#[repr(C)]
#[derive(Clone, Copy, VertexData)]
pub struct Vertex {
    pub position: [f32; 2],
    pub color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, ConstantBuffer)]
pub struct Locals {
    pub scale: f32,
}

pub fn check_formats() {
    fn vertex<T: gfx::traits::Pod + gfx::pso::buffer::Structure<gfx::format::Format>>() {}
    fn constants<T: gfx::traits::Pod + gfx::pso::buffer::Structure<gfx::shade::ConstFormat>>() {}

    vertex::<Vertex>();
    constants::<Locals>();
}
