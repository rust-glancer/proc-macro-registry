use crossterm::event::KeyCode;
use ratatui_input_manager::keymap;

pub struct Screen {
    pub dismissed: bool,
}

#[keymap(backend = "crossterm")]
impl Screen {
    /// Dismiss the window.
    #[keybind(pressed(key = KeyCode::Esc))]
    fn dismiss(&mut self) {
        self.dismissed = true;
    }
}
