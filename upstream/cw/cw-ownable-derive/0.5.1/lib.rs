use cosmwasm_schema::{cw_serde, QueryResponses};
use cw_ownable::{cw_ownable_execute, cw_ownable_query};

#[cw_ownable_execute]
#[cw_serde]
pub enum ExecuteMsg {
    Send { value: u16 },
}

#[cw_ownable_query]
#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    #[returns(u16)]
    Count {},
}

pub fn messages() -> (ExecuteMsg, QueryMsg) {
    (
        ExecuteMsg::UpdateOwnership(cw_ownable::Action::AcceptOwnership),
        QueryMsg::Ownership {},
    )
}

#[cw_ownable_execute]
pub enum GenericExecute<T = u16> {
    Set(T),
}

pub fn generic_message() -> GenericExecute {
    GenericExecute::UpdateOwnership(cw_ownable::Action::AcceptOwnership)
}
