use nice_plug::prelude::{BoolParam, Enum, ParamPtr, Params};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;

#[derive(Enum)]
pub enum Mode {
    #[id = "clean"]
    Clean = 5,
    #[id = "overdrive"]
    #[name = "Over Drive"]
    Drive = 2,
}

#[derive(Params)]
pub struct Filter {
    #[id = "active"]
    pub active: BoolParam,
}

#[derive(Params)]
pub struct Settings {
    #[persist = "armed"]
    pub armed: AtomicBool,
    #[nested]
    pub filter: Filter,
}

pub fn mode(index: usize) -> (&'static str, Option<&'static str>) {
    let index = Mode::from_index(index).to_index();
    (Mode::variants()[index], Mode::ids().map(|ids| ids[index]))
}

pub fn state(settings: &Settings) -> (Vec<(String, ParamPtr, String)>, BTreeMap<String, String>) {
    let serialized = settings.serialize_fields();
    settings.deserialize_fields(&serialized);
    (settings.param_map(), serialized)
}
