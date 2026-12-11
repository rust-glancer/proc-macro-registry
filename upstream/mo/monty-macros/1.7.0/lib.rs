use monty_macros::{ToArgs, explicit_discriminants};

#[explicit_discriminants(checksum = 0xdaa1_bff2_8ba7_0b42)]
pub enum Event {
    Created = 1,
    Updated = 7,
}

pub struct CallArgs;

impl CallArgs {
    fn new() -> Self {
        Self
    }
}

mod args {
    pub trait ToArgs {
        fn to_args(self) -> crate::CallArgs;
    }
}

#[derive(ToArgs)]
struct Empty;

pub fn witness() -> CallArgs {
    args::ToArgs::to_args(Empty)
}
