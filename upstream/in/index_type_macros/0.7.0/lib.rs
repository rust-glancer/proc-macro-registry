use index_type::{IndexTooBigError, IndexType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, IndexType)]
pub struct NodeId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, IndexType)]
#[index_type(error = EdgeError)]
pub struct EdgeId(core::num::NonZeroU32);

#[derive(Debug, Clone, Copy, IndexTooBigError)]
#[index_too_big_error(msg = "edge index too big")]
pub struct EdgeError;
