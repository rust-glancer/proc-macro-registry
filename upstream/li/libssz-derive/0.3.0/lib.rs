use libssz::{SszDecode, SszEncode};
use libssz_derive::{HashTreeRoot, SszDecode, SszEncode};
use libssz_merkle::HashTreeRoot;

#[derive(SszEncode, SszDecode, HashTreeRoot)]
pub struct Transaction {
    pub amount: u64,
    pub key: [u8; 32],
}

#[derive(SszEncode, SszDecode, HashTreeRoot)]
#[ssz(transparent)]
pub struct Amount(pub u64);

#[derive(SszEncode, SszDecode, HashTreeRoot)]
#[ssz(enum_behaviour = "union")]
pub enum Payload {
    Empty,
    Amount(Amount),
}

#[derive(HashTreeRoot)]
#[ssz(progressive_container, active_fields = [1, 0, 1])]
pub struct Progressive {
    pub id: u64,
    pub amount: u32,
}

pub fn decode(bytes: &[u8]) -> Result<Transaction, libssz::DecodeError> {
    Transaction::from_ssz_bytes(bytes)
}

pub fn encode(value: &Transaction) -> Vec<u8> {
    value.to_ssz()
}

pub fn transaction_root(
    value: &Transaction,
    hasher: &impl libssz_merkle::Sha256Hasher,
) -> libssz_merkle::Node {
    value.hash_tree_root(hasher)
}
