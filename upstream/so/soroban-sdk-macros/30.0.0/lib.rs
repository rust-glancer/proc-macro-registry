use soroban_sdk::{contract, contracterror, contracttype, symbol_short, Address, Env, Symbol, Val};

#[contract]
pub struct Counter;

#[contracttype]
pub struct Stored {
    pub count: u32,
}

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Failure {
    Missing = 1,
    TooLarge = 2,
}

pub const KEY: Symbol = symbol_short!("balance");

pub fn client<'a>(env: &Env, address: &Address) -> CounterClient<'a> {
    CounterClient::new(env, address)
}

pub fn stored(env: &Env, value: &Val) -> Result<Stored, soroban_sdk::ConversionError> {
    soroban_sdk::TryFromVal::try_from_val(env, value)
}

pub fn error() -> soroban_sdk::InvokeError {
    Failure::Missing.into()
}
