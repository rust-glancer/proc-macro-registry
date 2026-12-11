#![allow(dead_code)]

use egui_probe::EguiProbe;

#[derive(EguiProbe)]
pub struct Settings {
    #[egui_probe(range = 0..=100)]
    volume: u32,
    #[egui_probe(skip)]
    cache: bool,
}

#[derive(EguiProbe)]
#[egui_probe(transparent)]
pub struct Volume(#[egui_probe(range = 0..=100)] u32);

#[derive(EguiProbe)]
#[egui_probe(where T: EguiProbe,)]
pub struct Wrapper<T>
where
    T: Clone,
{
    value: T,
}
