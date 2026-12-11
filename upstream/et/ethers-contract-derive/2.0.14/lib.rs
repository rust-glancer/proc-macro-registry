use ethers_contract::{Eip712, EthAbiCodec, EthAbiType, EthCall, EthDisplay, EthError, EthEvent};

#[derive(Clone, EthAbiType, EthAbiCodec, EthDisplay, Eip712)]
#[eip712(name = "Payload", version = "1", chain_id = 1)]
pub struct Payload {
    pub amount: u64,
}

#[derive(Clone, EthCall)]
#[ethcall(name = "go", abi = "go(uint64)")]
pub struct Call {
    pub amount: u64,
}

#[derive(Clone, EthError)]
pub struct CallFault {
    pub code: u64,
}

#[derive(Clone, EthEvent)]
#[ethevent(name = "Settled")]
pub struct Settlement {
    #[ethevent(indexed)]
    pub amount: u64,
}
