#[cfg(target_arch = "wasm32")]
wasm_minimal_protocol::initiate_protocol!();

#[cfg_attr(target_arch = "wasm32", wasm_minimal_protocol::wasm_func)]
pub fn concatenate(left: &[u8], right: &mut [u8]) -> Vec<u8> {
    left.iter().chain(right.iter()).copied().collect()
}
