use widgetui::{App, Set, State, set};

#[derive(State)]
pub struct Theme;

#[set]
pub fn Controls(app: App) -> App {
    app
}

pub fn register(app: App) -> App {
    Controls.register_set(app)
}
