#[macro_use]
extern crate debug_stub_derive;

pub struct Secret;

#[derive(DebugStub)]
pub struct Record {
    pub id: usize,
    #[debug_stub = "redacted"]
    pub token: Secret,
    #[debug_stub(some = "content")]
    pub optional: Option<Secret>,
}
