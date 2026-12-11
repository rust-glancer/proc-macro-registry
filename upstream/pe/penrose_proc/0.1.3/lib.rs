use penrose_proc::stubbed_companion_trait;

#[stubbed_companion_trait]
pub trait Render {
    #[stub(0u32)]
    fn scale(&self, width: u32) -> u32;
}

pub struct Renderer;

impl StubRender for Renderer {
    fn mock_scale(&self, width: u32) -> u32 {
        2 * width
    }
}

pub fn scale() -> u32 {
    Renderer.scale(12)
}
