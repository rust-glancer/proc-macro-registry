use std::str::FromStr;

pub type ToolError = std::convert::Infallible;
pub type JsonRpcResponse = ();

#[derive(Clone, Copy, Debug, Default)]
pub struct Address;

impl FromStr for Address {
    type Err = ToolError;

    fn from_str(_: &str) -> Result<Self, Self::Err> {
        Ok(Self)
    }
}

pub struct Contract;

impl Contract {
    pub fn load(_: &[u8]) -> Result<Self, ToolError> {
        Ok(Self)
    }
}

#[derive(Default)]
pub struct TransactionOptions;

impl TransactionOptions {
    fn new() -> Self {
        Self
    }

    fn set_code(self, _: &str) -> Self {
        self
    }

    fn set_address(self, _: &str) -> Self {
        self
    }

    fn set_quota(self, _: Option<u64>) -> Self {
        self
    }
}

pub trait ClientExt<R, E> {
    fn send_raw_transaction(&mut self, tx: TransactionOptions) -> Result<R, E>;
    fn call(
        &self,
        sender: Option<&str>,
        to: &str,
        code: Option<&str>,
        height: &str,
        flag: bool,
    ) -> Result<R, E>;
}

pub trait ContractCall<R, E> {
    fn prepare_call_args(
        &self,
        name: &str,
        values: &[&str],
        to: Option<Address>,
    ) -> Result<(String, String), E>;
    fn contract_send_tx(
        &mut self,
        name: &str,
        values: &[&str],
        quota: Option<u64>,
        to: Option<Address>,
    ) -> Result<R, E>;
    fn contract_call(
        &self,
        name: &str,
        values: &[&str],
        to: Option<Address>,
        height: Option<&str>,
    ) -> Result<R, E>;
}

pub trait SampleFactory<T, R, E> {
    fn create(client: T) -> Self;
}

fn remove_0x(value: &str) -> &str {
    value.trim_start_matches("0x")
}

fn contract_encode_input(
    _: &Contract,
    _: &str,
    _: &[String],
    _: bool,
) -> Result<String, ToolError> {
    Ok(String::new())
}

#[derive(tool_derive::ContractExt)]
#[contract(name = "SampleFactory", addr = "0000", path = "abi.json")]
pub struct Sample<T> {
    client: T,
    address: Address,
    contract: Contract,
}
