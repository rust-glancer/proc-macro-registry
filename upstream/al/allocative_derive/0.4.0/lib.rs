use allocative::{root as allocation_root, Allocative as VisitAllocations, Visitor};

fn visit_count(_: &u32, _: &mut Visitor<'_>) {}

#[derive(VisitAllocations)]
pub struct Record<T> {
    pub value: T,
    #[allocative(visit = visit_count)]
    pub count: u32,
    #[allocative(skip)]
    pub spare: u8,
}

#[derive(VisitAllocations)]
#[allocative(skip)]
pub struct Opaque<T>(pub T);

#[allocation_root]
pub static CURRENT: Record<u8> = Record {
    value: 7,
    count: 1,
    spare: 0,
};

#[test]
fn reexports_expose_generic_visitation_and_preserve_static_roots() {
    let record = Record {
        value: vec![1u8, 2, 3],
        count: 3,
        spare: 0,
    };
    assert!(allocative::size_of_reachable(&record) > core::mem::size_of_val(&record));
    assert_eq!(CURRENT.value, 7);
    let opaque = Opaque(|| {});
    assert_eq!(
        allocative::size_of_reachable(&opaque),
        core::mem::size_of_val(&opaque)
    );
}
