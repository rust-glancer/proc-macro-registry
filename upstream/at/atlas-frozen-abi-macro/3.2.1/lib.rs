use atlas_frozen_abi_macro::{frozen_abi, AbiEnumVisitor, AbiExample, StableAbi};

#[frozen_abi(api_digest = "fixture-api")]
#[derive(AbiEnumVisitor, AbiExample, StableAbi, serde::Serialize)]
pub enum Mode {
    Active,
}

pub fn example() -> Mode {
    <Mode as atlas_frozen_abi::abi_example::AbiExample>::example()
}
