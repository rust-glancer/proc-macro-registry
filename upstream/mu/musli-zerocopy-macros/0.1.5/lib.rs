use musli_zerocopy as runtime;

#[derive(musli_zerocopy::ZeroCopy)]
#[repr(transparent)]
pub struct Metadata {
    value: u32,
}

#[derive(musli_zerocopy::ZeroCopy, musli_zerocopy::Visit)]
#[repr(C)]
#[visit(crate = runtime)]
pub struct Entry {
    id: u32,
    meta: Metadata,
}
