use bevy_app::AppLabel;
use bevy_derive::{Deref, DerefMut, EnumVariantMeta};

#[derive(Deref, DerefMut)]
pub struct Text(pub String);

#[derive(Deref)]
pub struct Named<T> {
    pub value: T,
}

#[derive(EnumVariantMeta)]
pub enum Mode {
    View,
    Edit(u32),
}

#[derive(AppLabel)]
pub enum Window {
    Main,
    #[app_label(ignore_fields)]
    Preview(u32),
}

pub fn edit(text: &mut Text, suffix: Named<String>) {
    text.push_str(suffix.as_str());
}

pub fn describe(window: Window, mode: Mode) -> (&'static str, &'static str, usize) {
    (
        window.as_str(),
        mode.enum_variant_name(),
        mode.enum_variant_index(),
    )
}
