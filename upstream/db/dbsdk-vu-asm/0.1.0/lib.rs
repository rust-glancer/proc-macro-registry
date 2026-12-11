use dbsdk_vu_asm::vu_asm;

pub const COPY_POSITION: [u32; 3] = vu_asm! {
    ld r2 3
    st pos r2
};
pub const TERMINATE: [u32; 2] = vu_asm!(end);

const _: () = assert!(COPY_POSITION[0] == (2 << 6) | (3 << 10));
const _: () = assert!(COPY_POSITION[1] == 1 | (2 << 10));
const _: () = assert!(COPY_POSITION[2] == 0x3f);
