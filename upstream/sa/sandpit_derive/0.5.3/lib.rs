use sandpit::{Tag, Trace, TraceLeaf};

#[derive(Trace)]
pub struct Root {
    pub number: u8,
}

#[derive(TraceLeaf)]
pub enum Key {
    Empty,
    Byte(u8),
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Tag)]
pub enum Kind {
    First,
    Second,
}

#[derive(Trace)]
pub enum RootState {
    None,
    Active(Root),
    Pending { root: Root },
}
