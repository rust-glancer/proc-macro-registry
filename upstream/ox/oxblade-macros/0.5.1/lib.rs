use oxblade::{Shape, Shared, TemplateData, View};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Shape, TemplateData, View, Shared)]
#[view("pages.cards")]
pub struct Cards {
    pub title: String,
}

#[derive(Shape, Deserialize)]
pub struct Card {
    pub label: String,
}

#[oxblade::component]
impl Card {}

#[derive(Deserialize, Shape)]
pub struct Record {
    pub value: u32,
}

#[oxblade::methods]
impl Record {
    pub fn get(&self) -> u32 {
        self.value
    }
}
