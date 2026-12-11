use appcui::prelude::*;

#[derive(SceneType, Clone, Copy)]
pub enum Screen {
    Title,
    Play,
}

#[derive(SharedData)]
pub struct Score {
    pub points: u32,
}

#[derive(EnumSelector, Eq, PartialEq, Clone, Copy)]
pub enum Shape {
    #[VariantInfo(name = "Round", description = "A circle")]
    Circle,
    Square,
}

#[derive(DropDownListType)]
pub enum Sport {
    #[VariantInfo(symbol = "S")]
    Swim,
    Run,
}

#[derive(ListItem)]
pub struct Profile {
    #[Column(name: "Player", width: 10)]
    name: String,
}

pub fn make_controls() -> (Button, Label, Panel, Layout, TextField) {
    (
        button!("caption: 'OK', x: 0, y: 0, w: 12, h: 1"),
        label!("caption: 'Ready', x: 0, y: 0, w: 12, h: 1"),
        panel!("caption: 'Options', x: 0, y: 0, w: 12, h: 3"),
        layout!("x: 0, y: 0, w: 20, h: 2"),
        textfield!("x: 0, y: 0, w: 12, h: 1"),
    )
}

pub fn additional_controls() -> (CheckBox, ComboBox, TextArea) {
    (
        checkbox!("caption: 'Enabled', x: 0, y: 0, w: 12"),
        combobox!("items: ['One', 'Two'], x: 0, y: 1, w: 12"),
        textarea!("text: 'Notes', x: 0, y: 2, w: 12, h: 2"),
    )
}
