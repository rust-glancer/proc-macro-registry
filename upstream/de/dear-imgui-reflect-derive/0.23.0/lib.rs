use dear_imgui_reflect::{ImGuiReflect, Inspector};

#[derive(dear_imgui_reflect_derive::ImGuiReflect)]
pub struct Settings {
    #[imgui(name = "Display label")]
    pub label: String,
    pub count: i32,
    #[imgui(skip)]
    pub internal: usize,
}

pub fn edit(settings: &mut Settings, inspector: &mut Inspector<'_, '_>) -> bool {
    settings.imgui_reflect(inspector, "Settings")
}

#[derive(dear_imgui_reflect_derive::ImGuiReflect)]
#[imgui(enum_style = "radio")]
pub enum Mode {
    Hidden,
    Visible(u16),
    Custom { title: String },
}

pub fn edit_mode(mode: &mut Mode, inspector: &mut Inspector<'_, '_>) -> bool {
    mode.imgui_reflect(inspector, "Mode")
}
