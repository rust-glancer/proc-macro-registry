use cbor_macro::{cbo, cbor, pretty, pretty_bytes};
use cboritem::CborItem;

pub const EMPTY: CborItem<'static> = cbor!([]);
pub const ITEM: CborItem<'static> = cbo!("[1, 2]");
pub const ZERO: CborItem<'static> = pretty!("00");
pub const BYTES: &[u8; 2] = pretty_bytes!("ff # note\n 0a");

const _: () = {
    assert!(BYTES[0] == 0xff);
    assert!(BYTES[1] == 0x0a);
};
