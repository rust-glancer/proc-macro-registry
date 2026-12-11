#[cs_easy_jsonrpc_proc_macro_mwc::rpc]
pub trait Counter {
    fn reset(&self);
    fn add(&self, delta: u16) -> u32;
}
