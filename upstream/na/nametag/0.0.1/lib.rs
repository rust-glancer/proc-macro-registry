use lazy_static::lazy_static;

nametag::setup_names!(WIDGET, PANEL);

pub fn widget_name() -> String {
    to_string(WIDGET)
}
