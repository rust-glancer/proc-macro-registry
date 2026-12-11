use agsol_common::{AccountState, MaxSerializedLen};
use borsh::{BorshDeserialize, BorshSerialize};

#[derive(AccountState, BorshDeserialize, BorshSerialize, MaxSerializedLen)]
pub struct Packet {
    pub tag: u8,
    pub bytes: [u8; 8],
    #[len(32)]
    pub name: String,
}
