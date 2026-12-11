use waterui::{
    Identifiable, View,
    reactive::{Binding, project::Project},
};

#[derive(Identifiable)]
pub struct Person {
    #[id]
    pub slug: String,
}

#[waterui::form]
pub struct Settings {
    pub visible: bool,
}

#[waterui::state]
#[derive(Clone)]
pub struct Mode(pub bool);

pub fn project(settings: &Binding<Settings>) -> SettingsProjected {
    Settings::project(settings)
}

#[waterui_macros::view_builder]
pub fn card(visible: Binding<bool>) -> impl View {
    if visible {
        waterui::text!("Visible")
    } else {
        waterui::text!("Hidden")
    }
}

pub fn program() -> waterui::webview::JsProgram {
    waterui::js_file!("setup.js")
}

pub fn translated_text() -> waterui::text::Text {
    waterui::text!("Save" @ "menu")
}

pub fn translation_catalog() -> waterui::locale::TranslationCatalog {
    waterui::catalog!()
}

pub async fn read_title(
    view: &waterui::webview::WebView,
) -> Result<String, waterui::webview::JsError> {
    waterui::exec_file!(view, "setup.js").await?;
    waterui::exec!(view, "window.ready = true").await?;
    waterui::eval!(view, "document.title").await
}
