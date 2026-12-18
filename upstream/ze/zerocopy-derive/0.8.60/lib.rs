use core::hash::Hash;

use zerocopy::{
    ByteEq, ByteHash, FromBytes, FromZeros, Immutable, IntoBytes, KnownLayout, SplitAt,
    TryFromBytes, Unalign, Unaligned,
};

#[derive(Immutable, FromBytes, IntoBytes)]
#[repr(transparent)]
pub struct Word<T>(pub T);

pub fn word_bits(value: &Word<u16>) -> &[u8] {
    value.as_bytes()
}

pub fn zero_word() -> Word<u16> {
    Word::new_zeroed()
}

pub fn assert_checked<T: TryFromBytes>() {}

pub fn word_is_checked() {
    assert_checked::<Word<u16>>();
}

#[derive(TryFromBytes)]
#[repr(u8)]
pub enum Flag {
    No,
    Yes,
}

pub fn flag_is_checked() {
    assert_checked::<Flag>();
}

#[derive(FromZeros)]
#[repr(u8)]
pub enum State {
    Ready = 1,
    Waiting = 0,
}

pub fn waiting() -> State {
    State::new_zeroed()
}

#[derive(KnownLayout, SplitAt, Unaligned, IntoBytes)]
#[repr(C, packed)]
pub struct Packet {
    pub tag: u8,
    pub tail: [u16],
}

pub fn split_element<T: ?Sized + SplitAt<Elem = Unalign<u16>>>() {}

pub fn packet_types() {
    split_element::<Packet>();
}

pub fn check_unit_metadata<T: KnownLayout<PointerMetadata = ()>>() {}

#[derive(KnownLayout, Immutable, IntoBytes, ByteEq, ByteHash)]
#[repr(transparent)]
pub struct Header(pub u32);

pub fn equality_and_hash<T: Eq + Hash>(value: T) -> T {
    value
}

pub fn header(value: Header) -> Header {
    check_unit_metadata::<Header>();
    equality_and_hash(value)
}

#[cfg(feature = "check-negative")]
pub fn padding_is_not_into_bytes(value: &Padded) -> &[u8] {
    value.as_bytes() // expected-error E0599
}

#[cfg(feature = "check-negative")]
#[repr(C)]
pub struct Padded {
    pub byte: u8,
    pub word: u32,
}

#[derive(KnownLayout)]
#[repr(C)]
pub struct Envelope<T: ?Sized> {
    pub header: u16,
    pub flags: u32,
    pub payload: T,
}

pub fn envelope_metadata<T: ?Sized + KnownLayout<PointerMetadata = usize>>() {}

pub fn envelope_has_slice_metadata() {
    envelope_metadata::<Envelope<[u8]>>();
}

#[repr(C)]
#[derive(KnownLayout, Immutable, IntoBytes)]
pub struct PacketHeader {
    pub len: u32,
    pub kind: u32,
}

pub fn header_bytes(header: &PacketHeader) -> &[u8] {
    header.as_bytes()
}

#[repr(C)]
#[derive(KnownLayout)]
pub struct Frame<T: ?Sized> {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
    pub e: u32,
    pub tail: T,
}

pub fn check_frame() {
    fn has_slice_metadata<T: ?Sized + KnownLayout<PointerMetadata = usize>>() {}
    has_slice_metadata::<Frame<[u32]>>();
}
