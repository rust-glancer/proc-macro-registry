use workflow_core::enums::Describe;
use workflow_core_macros::call_async_no_send;

#[derive(Clone, Describe)]
#[caption("Status")]
pub enum Status {
    /// Accepts work.
    #[describe(default = "Ready for work")]
    Ready,
    Stopped,
}

pub async fn value() -> Result<u32, String> {
    let value: u32 = call_async_no_send!(async { 7u32 });
    Ok(value)
}

workflow_core::seal!(0xe3b0, {});

pub const EMPTY_SEAL: u32 = SEAL;
