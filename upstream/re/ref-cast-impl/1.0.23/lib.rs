use core::marker::{PhantomData, PhantomPinned};
use ref_cast::{RefCast, RefCast as Cast};

#[derive(Cast)]
#[repr(transparent)]
pub struct View<T: ?Sized = str>(T)
where
    T: Send;

pub fn borrow(value: &str) -> &View<str> {
    View::ref_cast(value)
}

pub fn borrow_mut(value: &mut str) -> &mut View<str> {
    View::ref_cast_mut(value)
}

#[derive(Cast)]
#[repr(transparent)]
pub struct Bytes<'a> {
    pub lifetime: PhantomData<&'a ()>,
    pub pin: PhantomPinned,
    pub unit: (),
    pub value: [u8],
}

pub fn bytes(value: &[u8]) -> &Bytes<'_> {
    Bytes::ref_cast(value)
}

type Alias = PhantomData<()>;

#[derive(Cast)]
#[repr(C)]
pub struct Marker<const N: usize>(#[cfg_attr(all(), trivial)] Alias, PhantomData<[u8; N]>);

pub fn marker<const N: usize>(value: &PhantomData<[u8; N]>) -> &Marker<N> {
    Marker::ref_cast(value)
}

#[derive(Cast)]
#[repr(C, packed)]
pub struct Octet(u8);

pub fn octet(value: &u8) -> &Octet {
    Octet::ref_cast(value)
}

#[cfg(feature = "check-negative")]
pub fn wrong_source(value: &u8) -> &View<str> {
    View::<str>::ref_cast(value) // expected-error E0308
}

#[derive(ref_cast::RefCastCustom)]
#[repr(transparent)]
pub struct Frame([u8]);

#[ref_cast::ref_cast_custom]
pub fn frame<'a>(data: &'a [u8]) -> &'a Frame;

pub fn view_frame(data: &[u8]) -> &Frame {
    frame(data)
}

#[derive(ref_cast::RefCastCustom)]
#[repr(transparent)]
pub struct Wrap<T: ?Sized>(T);

#[ref_cast::ref_cast_custom]
pub const fn wrap<T: ?Sized>(v: &T) -> &Wrap<T>
where
    T: Sync;

#[ref_cast::ref_cast_custom]
pub unsafe fn frame_mut(v: &mut [u8]) -> &mut Frame;

pub const BANNER: &Wrap<str> = wrap("hello");
