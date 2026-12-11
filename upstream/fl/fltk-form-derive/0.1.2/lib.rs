use fltk::prelude::*;
use fltk::{group, menu, output};
use fltk_form::FltkForm;

#[derive(Clone, Copy, Debug, fltk_form_derive::FltkForm)]
pub enum Mode {
    Auto,
    Manual,
}

#[derive(fltk_form_derive::FltkForm)]
pub struct Settings {
    pub enabled: bool,
    pub mode: Mode,
}

pub fn view(settings: &Settings) -> Box<dyn WidgetExt> {
    settings.view()
}
