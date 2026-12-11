use id_effect::{Effect, EffectData, ProviderSpecDerive, Schema, caps, effect, effect_tagged};
use id_effect_sql::{Entity, FromRow};

#[effect_tagged("entry")]
#[derive(EffectData)]
pub struct Tagged {
    pub value: u32,
}

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Entry {
    #[schema("entry_name")]
    pub name: String,
}

#[derive(FromRow, Entity)]
#[entity(table = "entries")]
pub struct EntryRow {
    #[entity(id)]
    pub id: i64,
    pub name: String,
}

pub struct Settings(pub u32);

#[derive(ProviderSpecDerive)]
#[provides(Settings, with = || Settings(1))]
pub struct SettingsProvider;

pub fn value() -> Effect<u32> {
    effect!({ 4 })
}

pub type Environment = caps!(Settings, Entry);
