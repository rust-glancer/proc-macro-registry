use cosmwasm_schema::{cw_serde, QueryResponses};
use pfc_whitelist_derive::{pfc_whitelist_exec, pfc_whitelist_query};

#[pfc_whitelist_exec]
#[cw_serde]
pub enum Execute {
    Ping {},
}

#[pfc_whitelist_query]
#[cw_serde]
#[derive(QueryResponses)]
pub enum Query {
    #[returns(())]
    Ping {},
}

pub fn messages() -> (Execute, Query) {
    (
        Execute::RemoveFromWhitelist {
            address: "address".to_owned(),
        },
        Query::Whitelist {
            start_after: None,
            limit: Some(10),
        },
    )
}

#[pfc_whitelist_exec]
pub enum GenericExecute<T>
where
    T: Clone,
{
    Echo(T),
}
