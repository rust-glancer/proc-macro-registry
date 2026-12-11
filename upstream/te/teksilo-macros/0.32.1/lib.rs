use teksilo::widgets::VStack;
use teksilo::{IntentKind, teksu};

#[derive(IntentKind)]
pub enum AppIntent {
    #[name = "app.refresh"]
    Refresh,
    #[name = "app.open"]
    Open(String),
}

pub fn panel() -> VStack {
    teksu!(VStack { spacing: 10.0 })
}
