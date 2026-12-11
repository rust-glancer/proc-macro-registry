use rkyv::{
    Archive as ToArchive, Deserialize as ReadArchive, Portable as StableLayout,
    Serialize as WriteArchive,
};

#[derive(ToArchive, WriteArchive, ReadArchive)]
#[rkyv(archived = ArchivedRecord, resolver = RecordPlan)]
pub struct Record<T> {
    pub value: T,
}

#[derive(ToArchive, WriteArchive, ReadArchive)]
pub enum Data {
    Empty,
    Word(u32),
    Pair { value: u32 },
}

#[derive(ToArchive, WriteArchive, ReadArchive)]
pub struct Wrapped(#[rkyv(with = rkyv::with::Skip)] pub u8);

#[derive(StableLayout)]
#[repr(C)]
pub struct Stable<T> {
    pub value: T,
}

#[test]
fn callers_can_name_and_use_the_generated_types() {
    fn needs_archive<
        T: rkyv::Archive<Archived = ArchivedRecord<u32>, Resolver = RecordPlan<u32>>,
    >() {
    }
    fn needs_portable<T: rkyv::Portable>() {}

    needs_archive::<Record<u32>>();
    needs_portable::<Stable<u8>>();
    needs_portable::<ArchivedRecord<u32>>();
    let _: ArchivedData = ArchivedData::Empty;
    let _: Option<<Wrapped as rkyv::Archive>::Archived> = None;

    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&Record { value: 42u32 }).unwrap();
    let value: Record<u32> = rkyv::from_bytes::<_, rkyv::rancor::Error>(&bytes).unwrap();
    assert_eq!(value.value, 42);
}

pub trait Allowed {}

impl Allowed for u32 {}

pub trait Capability {}

impl<T: ?Sized> Capability for T {}

#[derive(ToArchive, WriteArchive, ReadArchive)]
#[rkyv(
    archive_bounds(T: Allowed),
    serialize_bounds(__S: Capability),
    deserialize_bounds(__D: Capability)
)]
pub struct Bounded<T> {
    pub value: T,
}

pub fn archive_with_explicit_bounds() -> Bounded<u32> {
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&Bounded { value: 42u32 }).unwrap();
    rkyv::from_bytes::<_, rkyv::rancor::Error>(&bytes).unwrap()
}
