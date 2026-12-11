#[derive(ux_macro::Getters)]
pub struct Readable<T> {
    value: T,
}

#[derive(ux_macro::Setters)]
pub struct Legacy {
    count: u32,
}

mod application {
    pub fn init() {}
    pub fn run() {}
    pub fn quit() {}
}

#[derive(ux_macro::Application)]
pub struct App;

impl App {
    fn new() -> Self {
        Self
    }
}

pub fn read() -> (u32, App) {
    let data = Legacy { count: 7 };
    let app = App::run();
    App::quit();
    (*data.count(), app)
}
