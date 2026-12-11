use focusable::{Focus, FocusContainer};

#[derive(Focus)]
pub struct Button {
    is_focused: bool,
}

#[derive(FocusContainer)]
pub struct Menu {
    children: Vec<Button>,
}

pub fn focus(menu: &mut Menu) {
    menu.focus_first();
}
