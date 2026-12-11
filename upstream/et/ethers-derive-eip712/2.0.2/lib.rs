use ethers_contract::EthAbiType;
use ethers_core::types::transaction::eip712::Eip712;
use ethers_derive_eip712::Eip712;

#[derive(Clone, Debug, Eip712, EthAbiType)]
#[eip712(
    name = "Orders",
    version = "1",
    chain_id = 1,
    verifying_contract = "0x0000000000000000000000000000000000000000"
)]
pub struct Order {
    pub id: u64,
}

pub fn domain_hash(order: &Order) -> Result<[u8; 32], <Order as Eip712>::Error> {
    order.domain_separator()
}
