use crossterm_keybind::{KeyBind, KeyBindTrait};

#[derive(KeyBind)]
pub enum Event {
    #[keybindings["Control+c"]]
    Quit,
    #[keybindings["?"]]
    Help,
}

pub fn dispatch(event: &crossterm_keybind::event::KeyEvent) -> Vec<Event> {
    Event::dispatch(event)
}

pub fn example() -> String {
    Event::toml_example()
}
