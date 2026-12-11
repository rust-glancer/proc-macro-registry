#![allow(dead_code)]

#[derive(facet::Facet)]
struct Options {
    #[facet(rename = "label", skip_serializing_if = String::is_empty)]
    name: String,
}

struct Task;

impl Task {
    fn reset(&mut self) {}

    #[facet::on_error(self.reset())]
    fn run(&mut self) -> Result<(), ()> {
        Err(())
    }
}

#[facet::facet_fn]
fn transform<T>(value: T) -> T {
    value
}

pub fn shape_name() -> &'static str {
    facet::fn_shape!(transform<u32>).name
}
