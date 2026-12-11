use boot_core::{contract, CwInterface, Empty};

#[derive(Debug, serde::Serialize)]
pub struct InstantiateMsg;

#[derive(Debug, serde::Serialize)]
pub struct ExecuteMsg;

#[derive(Debug, serde::Serialize)]
pub struct QueryMsg;

#[contract(InstantiateMsg, ExecuteMsg, QueryMsg, Empty)]
struct Counter;

pub fn messages<Chain: boot_core::CwEnv>()
where
    Counter<Chain>: CwInterface<
        InstantiateMsg = InstantiateMsg,
        ExecuteMsg = ExecuteMsg,
        QueryMsg = QueryMsg,
        MigrateMsg = Empty,
    >,
{
}
