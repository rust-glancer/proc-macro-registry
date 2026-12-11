use starknet::core::types::FieldElement;
use starknet::providers::Provider;

sb_starknet_abigen_macros::abigen!(Counter, "abi.json");

pub fn reader<P: Provider + Sync>(address: FieldElement, provider: &P) -> CounterReader<'_, P> {
    CounterReader::new(address, provider)
}
