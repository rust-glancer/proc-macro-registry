/// Helper outside the exported protocol.
#[rs2proto::ignore]
pub fn internal(value: u32) -> u32 {
    value + 1
}
