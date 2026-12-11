use clvm_traits::{FromClvm, ToClvm, apply_constants};

#[derive(ToClvm, FromClvm)]
#[apply_constants]
#[clvm(list)]
pub struct Record {
    #[clvm(constant = 51)]
    opcode: u8,
    pub value: u16,
}

pub fn check() -> Record {
    Record { value: 7 }
}
