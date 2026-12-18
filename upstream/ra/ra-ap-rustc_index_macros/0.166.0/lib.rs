use rustc_index::{Idx, newtype_index};

newtype_index! {
    #[gate_rustc_only]
    #[orderable]
    #[max = 255]
    #[debug_format = "slot{}"]
    pub struct Slot {
        const FIRST_SLOT = 0;
    }
}

newtype_index! {
    #[gate_rustc_only]
    pub(crate) struct FileId {}
}

pub fn check() {
    let mut slot = Slot::from_usize(1);
    slot += 2;
    let _: Slot = FIRST_SLOT + 3;
    let _: usize = slot.index();
    let _: u32 = slot.as_u32();
    let _: usize = slot.as_usize();
    let _: Slot = Slot::from_u16(2);
    let _: Slot = Slot::from_u32(3);
    let _: Slot = Slot::from(4u32);
    let _: Slot = Slot::from(5usize);
    let _: u32 = slot.into();
    let _: usize = slot.into();
    let _: u32 = Slot::MAX_AS_U32;
    assert!(Slot::ZERO < Slot::MAX);
    let _: FileId = Idx::new(0);
}
