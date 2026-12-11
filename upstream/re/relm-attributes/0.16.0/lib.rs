use gtk::prelude::*;
use relm::Widget;
use relm_attributes::widget;
use relm_derive::Msg;

pub struct Model {
    pub text: String,
}

#[derive(Msg)]
pub enum Event {
    Clear,
}

#[widget]
impl Widget for Win {
    fn model(text: String) -> Model {
        Model { text }
    }

    fn update(&mut self, event: Event) {
        match event {
            Event::Clear => self.model.text.clear(),
        }
    }

    view! {
        gtk::Window {
            title: &self.model.text,
        }
    }
}

pub fn window_root(widget: &Win) -> gtk::Window {
    widget.root()
}
