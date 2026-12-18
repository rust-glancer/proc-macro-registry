use ptr_meta::Pointee;

#[derive(Pointee)]
#[repr(C)]
pub struct Packet<T>
where
    T: std::fmt::Debug,
{
    pub offset: usize,
    pub payload: [T],
}

#[ptr_meta::pointee]
pub trait Payload {
    fn len(&self) -> usize;
}

pub type SliceMetadata = <Packet<u8> as Pointee>::Metadata;
pub type DynamicMetadata = <dyn Payload as Pointee>::Metadata;

#[ptr_meta::pointee]
pub trait Label<T>: Send + Sync
where
    T: Clone,
{
    fn next(&self) -> T;
}

pub type GenericMetadata = <dyn Label<u32> as Pointee>::Metadata;

#[ptr_meta::pointee]
pub trait ErrorTrace: std::fmt::Debug + std::fmt::Display + Send + Sync + 'static {}

#[ptr_meta::pointee(crate = ptr_meta)]
pub trait Reader<'a, T: Copy = u32, const N: usize = 2>
where
    T: 'a,
{
    fn read(&self) -> &'a [T; N];
}

pub type TraceMetadata = <dyn ErrorTrace as Pointee>::Metadata;
pub type ReadMetadata<'a> = <dyn Reader<'a, i32, 4> as Pointee>::Metadata;
