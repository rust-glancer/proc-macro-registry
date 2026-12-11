use makepad_widgets::*;

#[derive(Live, LiveHook, Widget)]
pub struct Pane {
    #[walk]
    walk: Walk,
}

impl Widget for Pane {}

pub fn inspect(pane: &PaneRef) -> Option<std::cell::Ref<'_, Pane>> {
    pane.borrow()
}
