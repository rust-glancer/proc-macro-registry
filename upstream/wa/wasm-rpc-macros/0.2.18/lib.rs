extern crate self as ellipticoin;

use wasm_rpc::serde_cbor;
use wasm_rpc_macros::export_native;

// The upstream macro names this trait as ellipticoin::API.
pub trait API {
    fn width(&self) -> u32;
}

export_native! {
    const SCALE: u32 = 2;

    pub fn measure<Host: ellipticoin::API>(api: &mut Host, delta: u32) -> u32 {
        api.width() + delta * SCALE
    }
}

pub fn witness<Host: API>(api: &mut Host) -> serde_cbor::Value {
    native::call(api, "measure", vec![serde_cbor::Value::Integer(3)])
}
