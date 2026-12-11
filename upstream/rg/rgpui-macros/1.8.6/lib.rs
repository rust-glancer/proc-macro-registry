#[derive(rgpui::Render)]
pub struct View;

#[derive(rgpui::IntoElement)]
pub struct Badge;

impl rgpui::RenderOnce for Badge {
    fn render(self, _window: &mut rgpui::Window, _cx: &mut rgpui::App) -> impl rgpui::IntoElement {
        rgpui::Empty
    }
}

#[derive(Clone, PartialEq, rgpui::Action)]
#[action(no_json, no_register)]
pub struct Open;

rgpui::register_action!(Open);

#[cfg(test)]
mod tests {
    #[rgpui::test(iterations = 1)]
    fn with_context(_cx: &mut rgpui::TestAppContext) {}
}

use rgpui::refineable::Refineable;

#[derive(Clone, rgpui_macros::Refineable)]
pub struct Size {
    pub width: u32,
}

pub fn with_width(width: u32) -> Size {
    SizeRefinement { width: Some(width) }.into()
}
