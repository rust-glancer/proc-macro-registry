use reth_codecs::{Compact, CompactZstd};

#[derive(Compact)]
pub struct Packet {
    pub height: u64,
}

#[derive(Compact)]
pub enum Either {
    Empty,
    Present(u128),
}

#[derive(CompactZstd)]
#[reth_zstd(
    compressor = reth_zstd_compressors::with_receipt_compressor,
    decompressor = reth_zstd_compressors::with_receipt_decompressor
)]
pub struct Compressed {
    pub state: u128,
}
