use iceoryx2_bb_derive_macros::{
    AtomicCopy, PlacementDefault, PlainOldDataWithoutPadding, ZeroCopySend, Zeroable,
};
use iceoryx2_bb_elementary_traits::{
    atomic_copy::AtomicCopy, placement_default::PlacementDefault,
    plain_old_data_without_padding::PlainOldDataWithoutPadding, zero_copy_send::ZeroCopySend,
    zeroable::Zeroable,
};

#[derive(Clone, Copy, AtomicCopy, PlacementDefault)]
pub struct Sample {
    pub index: u64,
    pub total: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Zeroable, ZeroCopySend, PlainOldDataWithoutPadding)]
#[type_name("wire_frame")]
pub struct Frame {
    pub payload: u64,
    pub other: [u8; 16],
}

pub fn use_traits(sample: &Sample, visit: &mut impl FnMut(usize, usize)) -> Frame {
    sample.for_each_field(0, visit);
    Frame::new_zeroed()
}
