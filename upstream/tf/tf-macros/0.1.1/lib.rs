#[tf_macros::serve]
pub async fn serve(_state: u8, _addr: u16, _route: u32, _structure: u64, bytes: Vec<u8>) -> usize {
    bytes.len()
}

#[tf_macros::accept]
pub async fn recv(_state: u8, _addr: u16, _framed: u32, _holder: u64) {}
