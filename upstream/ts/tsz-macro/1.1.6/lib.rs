extern crate alloc;

use tsz_compress::prelude::*;

#[derive(Debug, Copy, Clone, DeltaEncodable, CompressV2, DecompressV2)]
pub struct Reading {
    pub stamp: i64,
    pub level: i8,
}

pub fn compressor() -> compress::ReadingCompressorImpl {
    compress::ReadingCompressorImpl::new(16)
}
