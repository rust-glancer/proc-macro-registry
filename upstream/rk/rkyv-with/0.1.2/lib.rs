use rkyv::with::{ArchiveWith, DeserializeWith, SerializeWith};

pub struct Foreign {
    value: u32,
}

#[derive(rkyv::Archive, rkyv_with::ArchiveWith, rkyv_with::DeserializeWith)]
#[archive_with(from(Foreign))]
pub struct Wrapper {
    value: u32,
}

pub fn verify() {
    fn assert_archive<T>()
    where
        T: ArchiveWith<Foreign>
            + SerializeWith<Foreign, rkyv::ser::serializers::AllocSerializer<256>>
            + DeserializeWith<ArchivedWrapper, Foreign, rkyv::Infallible>,
    {
    }
    assert_archive::<Wrapper>();
}
