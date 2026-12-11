pub use fastrace as facade;

#[fastrace::trace(short_name = true, enter_on_poll = true)]
pub async fn handle(value: i32) -> i32 {
    value
}

#[fastrace::trace(name = "copy", properties = {"value": "{value}"}, crate = crate::facade)]
pub fn copy(value: u32) -> u32 {
    value
}
