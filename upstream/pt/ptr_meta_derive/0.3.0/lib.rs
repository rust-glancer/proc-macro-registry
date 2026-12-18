use ptr_meta::Pointee;

#[derive(Pointee)]
#[repr(C)]
pub struct Packet<T: ?Sized> {
    pub offset: usize,
    pub payload: T,
}

#[ptr_meta::pointee]
pub trait Payload {
    fn len(&self) -> usize;
}

pub type SliceMetadata = <Packet<[u8]> as Pointee>::Metadata;
pub type DynamicMetadata = <dyn Payload as Pointee>::Metadata;

#[ptr_meta::pointee]
pub trait Label<T>: Send + Sync
where
    T: Clone,
{
    fn next(&self) -> T;
}

pub type GenericMetadata = <dyn Label<u32> as Pointee>::Metadata;
