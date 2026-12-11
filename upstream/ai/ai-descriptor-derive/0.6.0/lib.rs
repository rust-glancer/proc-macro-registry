use ai_descriptor_derive::{ItemFeature, ItemWithFeatures};
use ai_descriptor_trait::{ItemFeature, ItemWithFeatures};
use std::borrow::Cow;

#[derive(ItemFeature)]
#[ai("Rhyme {0}")]
pub struct Rhyme(pub String);

#[derive(ItemFeature)]
pub enum Effect {
    #[ai("Hidden")]
    Invisibility,
    Healing(Rhyme),
}

#[derive(ItemWithFeatures)]
#[ai("Potion", Display)]
pub struct Potion {
    pub value: Effect,
    #[ai(feature_if_none = "None")]
    pub side_effect: Option<Effect>,
}

pub fn header(potion: &Potion) -> Cow<'_, str> {
    potion.header()
}

#[derive(ItemWithFeatures)]
pub enum Descriptor {
    #[ai(wrap = "ItemWithFeatures")]
    Potion(Potion),
    #[ai("Rhyme")]
    Rhyme(Rhyme),
}
