use core::hash::Hash;
use core::marker::PhantomData;

use bytemuck::{
    AnyBitPattern, ByteEq, ByteHash, CheckedBitPattern, Contiguous, NoUninit, Pod,
    TransparentWrapper, Zeroable,
};

#[derive(Clone, Copy, AnyBitPattern)]
pub struct Bits<T>(pub T)
where
    T: Copy;

pub fn zero_bits() -> Bits<u8> {
    Bits::zeroed()
}

#[derive(Clone, Copy, NoUninit, ByteEq, ByteHash)]
#[repr(transparent)]
pub struct ByteComparable(pub u32);

pub fn equality_and_hash<T: Eq + Hash>(value: T) -> T {
    value
}

pub fn byte_comparable(value: ByteComparable) -> ByteComparable {
    equality_and_hash(value)
}

#[derive(Clone, Copy, CheckedBitPattern, NoUninit)]
#[repr(u8)]
pub enum Flag {
    Off = 0,
    On = 4,
}

pub fn flag_is_valid(value: &u8) -> bool {
    Flag::is_valid_bit_pattern(value)
}

#[derive(Clone, Copy, CheckedBitPattern)]
#[repr(C)]
pub struct Switch {
    pub enabled: bool,
}

pub fn switch_is_valid(value: &SwitchBits) -> bool {
    Switch::is_valid_bit_pattern(value)
}

#[derive(Clone, Copy, Contiguous, Zeroable)]
#[repr(u8)]
pub enum State {
    Off,
    On,
    Paused,
}

pub fn state(value: u8) -> Option<State> {
    State::from_integer(value)
}

const _: () = assert!(State::MIN_VALUE == 0 && State::MAX_VALUE == 2);

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(transparent)]
pub struct Element<T>(pub T);

pub fn cast_element(value: u32) -> Element<u32> {
    bytemuck::cast(value)
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C, packed)]
pub struct Packed {
    pub byte: u8,
    pub word: u32,
}

pub fn packed_bytes(value: &Packed) -> &[u8] {
    bytemuck::bytes_of(value)
}

#[derive(TransparentWrapper)]
#[repr(transparent)]
pub struct Wrap<T: ?Sized>(pub T)
where
    T: Send;

pub fn borrow_wrap(value: &str) -> &Wrap<str> {
    Wrap::wrap_ref(value)
}

#[derive(Zeroable)]
#[zeroable(bound = "")]
pub struct Marker<T>(pub PhantomData<T>);

pub fn zero_marker() -> Marker<String> {
    Marker::zeroed()
}

#[cfg(feature = "check-negative")]
pub fn bad_source(value: &u64) -> &Wrap<u32> {
    Wrap::<u32>::wrap_ref(value) // expected-error E0308
}

#[derive(Clone, Copy, Contiguous)]
#[repr(i16)]
pub enum Level {
    Low = -2,
    Normal,
    High,
}

const _: () = assert!(Level::MIN_VALUE == -2 && Level::MAX_VALUE == 0);

#[derive(Clone, Copy, NoUninit)]
#[repr(C)]
pub enum SwitchState {
    Off = 1,
    On,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C, packed)]
pub struct Pair<T: Copy, U, const N: usize>(pub T, pub U, pub PhantomData<[u8; N]>)
where
    U: Copy;

pub fn vertex_bytes(vertex: &Vertex) -> &[u8] {
    bytemuck::bytes_of(vertex)
}
