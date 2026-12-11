use klvm_traits::{FromKlvm, ToKlvm, apply_constants};

#[derive(ToKlvm, FromKlvm)]
#[apply_constants]
#[klvm(list)]
pub struct Record {
    #[klvm(constant = 51)]
    opcode: u8,
    pub value: u16,
}

pub fn check() -> Record {
    Record { value: 7 }
}
