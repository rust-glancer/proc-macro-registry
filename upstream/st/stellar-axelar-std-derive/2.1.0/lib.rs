use stellar_axelar_std::{
    contract, contracterror, contractimpl, only_operator, only_owner, soroban_sdk, when_not_paused,
    Address, Env, IntoEvent, Operatable, Ownable, Pausable,
};

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ContractError {
    MigrationInProgress = 1,
    ContractPaused = 2,
}

#[derive(Debug, PartialEq, IntoEvent)]
#[event_name("owner_checked")]
pub struct OwnerCheckedEvent {
    pub owner: Address,
}

#[contract]
#[derive(Ownable, Operatable, Pausable)]
pub struct Contract;

#[contractimpl]
impl Contract {
    #[only_owner]
    #[only_operator]
    #[when_not_paused]
    pub fn verify(env: &Env) -> Result<(), ContractError> {
        let _ = env;
        Ok(())
    }
}
