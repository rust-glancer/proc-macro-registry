use default_constructor::meta_default_constructor;

#[derive(Default)]
pub struct Record {
    pub title: String,
    pub count: u32,
}

#[derive(Default)]
pub struct Outer {
    pub inner: Record,
}

pub fn record() -> Record {
    meta_default_constructor!([Into::into] Record { title: "hello", count: 1u32 })
}

pub fn nested() -> Outer {
    meta_default_constructor!([Into::into] Outer { inner: Record { title: "hello" } })
}
