use agoraui_runtimes::{BuildContext, IntoView};
use to_any::derive::ToAny;

#[derive(Debug, PartialEq, ToAny, agoraui::Stateless)]
pub struct Label(pub u8);

impl Label {
    fn build(&self, _context: &mut BuildContext) -> impl IntoView {}
}

#[derive(Debug, ToAny, agoraui_runtimes::StateObjectRT)]
pub struct LabelState;

impl LabelState {
    fn build(&self, _context: &mut BuildContext) -> impl IntoView {}
}

#[derive(Debug, PartialEq, ToAny, agoraui_runtimes::RenderRT)]
pub struct LabelRender {
    pub value: u8,
}

#[derive(Debug, ToAny)]
struct Object {}

impl agoraui_runtimes::RenderObjectLifecycle for Object {}

impl LabelRender {
    fn create_render_object(&self) -> Object {
        Object {}
    }

    fn render_object_children(&self) -> Vec<agoraui_runtimes::View> {
        Vec::new()
    }

    fn update_render_object(&self, _object: &mut Object) {}
}
