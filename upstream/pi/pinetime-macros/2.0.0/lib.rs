// The caller provides the Mynewt names used in the generated tokens.
pub mod mynewt {
    pub enum StrnRep {
        ByteStr(&'static [u8]),
    }

    pub mod encoding {
        pub mod tinycbor {
            pub unsafe fn cbor_encode_int(_encoder: usize, _value: i64) -> u32 {
                0
            }
        }
    }
}

use macros::{init_strn, out, safe_wrap, strn, try_cbor};

pub struct Strn {
    pub rep: mynewt::StrnRep,
}

impl Strn {
    pub const fn new(bytes: &'static [u8]) -> Self {
        Self {
            rep: mynewt::StrnRep::ByteStr(bytes),
        }
    }
}

pub static DEVICE: Strn = init_strn!("device");
pub static EMPTY: &Strn = strn!(());
pub static KEY: &Strn = strn!(stringify!(device));

pub fn mutable() -> u32 {
    let mut value = 1u32;
    *out!(value) += 1;
    value
}

pub type MynewtResult<T> = Result<T, ()>;

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct os_eventq {
    marker: u8,
}

#[safe_wrap]
extern "C" {
    pub fn os_eventq_run(queue: *mut os_eventq);
}

pub struct Context;
impl Context {
    fn check_result(&self, _result: u32) {}
}

static COAP_CONTEXT: Context = Context;

pub fn encode(encoder: usize, value: i64) {
    try_cbor!({
        cbor_encode_int(encoder, value);
    });
}
