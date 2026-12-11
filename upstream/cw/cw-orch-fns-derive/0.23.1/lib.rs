use cosmwasm_schema::{cw_serde, QueryResponses};
use cw_orch::{
    core::{
        environment::{ChainState, QueryHandler, TxHandler, TxResponse},
        CwEnvError,
    },
    ExecuteFns, QueryFns,
};

#[cw_serde]
#[derive(ExecuteFns)]
pub enum ExecuteMsg {
    #[cw_orch(payable)]
    Deposit {},
}

#[cw_serde]
#[derive(QueryFns, QueryResponses)]
pub enum QueryMsg {
    #[returns(u64)]
    Count {},
}

pub fn deposit<Chain, Contract>(
    contract: &Contract,
    amount: &[cosmwasm_std::Coin],
) -> Result<TxResponse<Chain>, CwEnvError>
where
    Chain: TxHandler,
    Contract: ExecuteMsgFns<Chain, ExecuteMsg>,
{
    contract.deposit(amount)
}

pub fn count<Chain, Contract>(contract: &Contract) -> Result<u64, CwEnvError>
where
    Chain: QueryHandler + ChainState,
    Contract: QueryMsgFns<Chain, QueryMsg>,
{
    contract.count()
}
