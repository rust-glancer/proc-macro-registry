use dfirtk_eventdata::*;
use evtx::SerializedEvtxRecord;
use serde_json::Value;

#[derive(dfirtk_sessionevent_derive::SessionEvent)]
#[event_data(
    event_id = 4624,
    description = "Logon",
    provider = "Microsoft-Windows-Security-Auditing",
    session_id = "None",
    username_path = "Event/User"
)]
pub struct Logon;
