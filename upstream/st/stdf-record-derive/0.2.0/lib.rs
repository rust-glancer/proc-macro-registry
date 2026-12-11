extern crate byte;
extern crate stdf_record_derive;

use byte::{ctx, BytesExt, TryRead, TryWrite};

#[derive(stdf_record_derive::STDFRecord)]
pub struct Count {
    pub value: u16,
}
