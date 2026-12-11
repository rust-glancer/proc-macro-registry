use pogo_attr::pogo;

#[pogo]
pub fn add(left: u32, right: u32) -> u32 {
    left + right
}
