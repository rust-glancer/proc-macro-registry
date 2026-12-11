#[derive(viewit::View)]
pub struct Wrapper<T> {
    value: T,
}

pub fn wrapping() -> Wrapper<u32> {
    Wrapper { value: 1 }.set_value(2)
}

#[viewit::viewit(vis_all = "pub(crate)", setters(prefix = "with", style = "ref"))]
pub struct Record {
    #[viewit(getter(skip))]
    id: u32,
    value: String,
}

pub fn change(record: &mut Record, value: String) {
    record.with_value(value);
}
