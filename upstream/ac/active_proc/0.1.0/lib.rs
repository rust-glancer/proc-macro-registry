use active_base::{ActiveRecord, ActiveStruct, RawRecord, RecordMut, RecordRef, RecordType};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, ActiveRecord)]
#[active_record(rename = "settings")]
pub struct Settings {
    pub enabled: bool,
}
