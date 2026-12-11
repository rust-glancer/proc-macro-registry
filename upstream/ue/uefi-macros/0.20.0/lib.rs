use uefi::{Guid, Identify, Status, entry, guid, proto::unsafe_protocol};

const EXAMPLE: Guid = guid!("12345678-9abc-def0-1234-56789abcdef0");

#[unsafe_protocol(EXAMPLE)]
pub struct Firmware;

pub fn check_protocol() -> Guid {
    Firmware::GUID
}

#[entry]
fn start() -> Status {
    Status::SUCCESS
}
