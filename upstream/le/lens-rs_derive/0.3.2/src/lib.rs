#[derive(lens_rs::Lens)]
pub struct Window {
    #[optic(ref)]
    pub _0: u32,
}

#[derive(lens_rs::Prism, lens_rs::Review)]
pub enum Event {
    #[optic(ref)]
    Some(u32),
    None,
}

pub fn built_in() -> lens_rs::Optics![_0._1] {
    lens_rs::optics!(_0._1)
}
