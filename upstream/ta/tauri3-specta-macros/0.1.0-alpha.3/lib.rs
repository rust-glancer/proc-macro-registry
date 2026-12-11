use tauri3_specta::{Bindings, Event, command, commands};

#[command(rename = "lookup")]
pub fn get_record(id: u32) -> String {
    id.to_string()
}

#[derive(specta::Type, Event)]
#[event(name = "records/updated")]
pub struct RecordUpdated {
    id: u32,
}

pub fn bindings() -> Bindings {
    commands![get_record]
}
