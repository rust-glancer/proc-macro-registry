use sc_chain_spec::{ChainSpecExtension, ChainSpecGroup, Fork, Forks, Group};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, ChainSpecGroup, ChainSpecExtension)]
pub struct Parameters {
    pub limit: u64,
    pub label: String,
}

#[derive(Clone, Serialize, Deserialize, ChainSpecExtension)]
pub struct Extra {
    #[forks]
    pub forks: Forks<u64, Parameters>,
}

pub fn roundtrip(parameters: Parameters) -> Option<Parameters> {
    let fork: ParametersFork = parameters.to_fork();
    fork.to_base()
}
