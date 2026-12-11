#[derive(Debug, gui::Widget, gui::Handleable)]
#[gui(default_new, Event = (), Message = ())]
pub struct Panel {
    id: gui::Id,
}

pub fn id(panel: &Panel) -> gui::Id {
    <Panel as gui::Object>::id(panel)
}
