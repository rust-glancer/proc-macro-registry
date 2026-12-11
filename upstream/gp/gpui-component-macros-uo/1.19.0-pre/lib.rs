use gpui::{App, Bounds, Pixels, Window};
use gpui_component::plot::Plot;
use gpui_component_macros::IntoPlot;

#[derive(IntoPlot)]
pub struct Trace;

impl Plot for Trace {
    fn paint(&mut self, _bounds: Bounds<Pixels>, _window: &mut Window, _cx: &mut App) {}
}
