use logcall::logcall;

#[logcall("info")]
pub async fn add(value: u32) -> u32 {
    value + 1
}

#[logcall(ok = "info", err = "error")]
pub fn checked(value: u32) -> Result<u32, &'static str> {
    value.checked_add(1).ok_or("overflow")
}
