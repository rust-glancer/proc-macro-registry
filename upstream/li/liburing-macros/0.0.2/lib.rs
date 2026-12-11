// The runtime used by the generated dispatcher is not a crates.io dependency.
// These types supply just the public calls made by the dispatcher.
extern crate self as liburing;

pub type Result<T> = std::result::Result<T, UringError>;

#[derive(Debug)]
pub enum UringError {
    InvalidSubsystemId(u8),
}

pub struct SubmissionContext<'a>(pub &'a mut ());

pub struct Completion {
    pub operation_id: OperationId,
}

pub struct OperationId(pub SubsystemId);

impl OperationId {
    pub fn subsystem_id(self) -> SubsystemId {
        self.0
    }
}

pub struct SubsystemId(pub u8);

impl SubsystemId {
    pub fn raw(self) -> u8 {
        self.0
    }
}

#[derive(liburing_macros::OperationPayloadCodec)]
pub struct Header {
    pub kind: u8,
    pub length: u32,
}

liburing_macros::define_subsystems! {
    pub enum Routes {
        Network = 1,
        Storage = 7,
    }
}
