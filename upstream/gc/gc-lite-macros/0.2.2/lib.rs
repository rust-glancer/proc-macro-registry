use gc_lite::GcTrace;

#[derive(GcTrace)]
pub struct Entry {
    name: String,
    #[gc(skip)]
    hint: usize,
}

#[derive(GcTrace)]
pub struct Wrapper(String);

#[derive(GcTrace)]
pub struct Marker;
