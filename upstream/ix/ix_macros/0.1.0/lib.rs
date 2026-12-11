use ix_macros::{Accounts, Instruction, Instructions};

pub enum Error {
    InvalidDiscriminator,
}

pub trait RawSerializable: Sized {
    const DISCRIMINATOR: &'static [u8];

    fn from_bytes(_data: &[u8]) -> Result<Self, Error> {
        Err(Error::InvalidDiscriminator)
    }
}

pub trait AccountIndex {
    fn index(self) -> usize;
}

#[derive(Instruction)]
#[ix_data(discriminator = [7, 3])]
pub struct Transfer;

#[derive(Instructions)]
pub enum Codec {
    Transfer(Transfer),
}

#[derive(Accounts)]
pub enum TransferAccount {
    Sender,
    Receiver,
}
