#![allow(dead_code)]

struct Resource;

impl dispose::Dispose for Resource {
    fn dispose(self) {}
}

impl dispose::DisposeWith<u32> for Resource {
    fn dispose_with(self, _: u32) {}
}

fn make_id() -> u32 {
    7
}

#[derive(dispose::Dispose)]
struct Pool<T>
where
    T: dispose::Dispose,
{
    #[dispose(iter)]
    resources: Vec<T>,
    #[dispose(ignore)]
    id: u32,
}

#[derive(dispose::Dispose)]
enum Resources {
    One(#[dispose(with = make_id())] Resource),
    None,
}

#[derive(dispose::Dispose)]
struct Siblings {
    #[dispose(with = .id)]
    resource: Resource,
    #[dispose(ignore)]
    id: u32,
}
