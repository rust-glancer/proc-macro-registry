pub use bigerror::ThinContext;

#[derive(ThinContext)]
pub struct Missing;

#[bigerror_derive::derive_ctx]
pub struct Denied;
