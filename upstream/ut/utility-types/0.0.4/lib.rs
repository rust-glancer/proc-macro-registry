use utility_types::{Partial, Required};

#[derive(Partial)]
#[partial(ident = RecordPatch, derive(Debug))]
pub struct Record {
    #[partial(default = 10)]
    pub count: u32,
    pub name: Option<String>,
}

#[derive(Required)]
#[required(ident = RequiredOptions)]
pub struct Options {
    pub count: Option<u32>,
}

pub fn from_patch(patch: RecordPatch) -> Record {
    patch.into()
}
