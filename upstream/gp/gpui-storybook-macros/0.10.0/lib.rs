#[derive(gpui_storybook::StoryControls)]
pub struct Status {
    #[storybook(control(label = "Ready"))]
    pub ready: bool,
}

#[derive(gpui_storybook::Substory)]
pub enum Mode {
    #[substory(key = "compact", title = "Compact")]
    Compact,
}

#[gpui_storybook::story_init]
pub fn setup(_cx: &mut gpui_kit::App) {}
