use structdoc::{Documentation, StructDoc};

pub fn custom() -> Documentation {
    Documentation::leaf("custom")
}

pub struct Opaque;

#[derive(StructDoc)]
pub struct Record<T> {
    pub first: T,
    #[structdoc(with = "custom")]
    pub other: Opaque,
    #[structdoc(skip)]
    pub internal: Opaque,
}

#[derive(StructDoc)]
pub struct Wrapped(pub String);

#[derive(StructDoc)]
pub enum Transport {
    Local,
    Remote,
}

pub fn document_record() -> Documentation {
    Record::<String>::document()
}

#[derive(StructDoc)]
pub struct Bounded<T>
where
    T: Copy,
{
    pub value: T,
}

pub fn document_bounded() -> Documentation {
    Bounded::<u32>::document()
}
