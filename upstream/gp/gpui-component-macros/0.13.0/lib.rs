use gpui::{App, Bounds, IntoElement, Pixels, RenderOnce, SharedString, Window};
use gpui_component::{
    IconNamed, icon_named,
    plot::{IntoPlot, Plot, PlotElement},
};

#[derive(IntoPlot)]
pub struct CustomPlot;

impl Plot for CustomPlot {
    fn paint(&mut self, _: Bounds<Pixels>, _: &mut Window, _: &mut App) {}
}

pub fn plot() -> PlotElement<CustomPlot> {
    CustomPlot.into_element()
}

icon_named!(Icons, "icons", [Debug, Copy]);

impl RenderOnce for Icons {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        gpui::div()
    }
}

pub fn marker_path() -> SharedString {
    Icons::Marker.path()
}
