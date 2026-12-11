#[easy_jsonrpc_mw::rpc]
pub trait Counter {
    fn reset(&self);
    fn add(&self, delta: u16) -> u32;
}
