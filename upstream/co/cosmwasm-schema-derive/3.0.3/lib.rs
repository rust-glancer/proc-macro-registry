use cosmwasm_schema::{Api, CwApi, QueryResponses, cw_serde, generate_api, write_api};

#[cw_serde]
pub struct Create {
    pub name: String,
}

#[cw_serde]
pub struct ReadResult {
    pub value: String,
}

#[cw_serde]
#[derive(QueryResponses)]
pub enum Query {
    #[returns(ReadResult)]
    ReadValue,
}

use cosmwasm_schema as runtime;

#[cw_serde(crate = "crate::runtime")]
pub struct Aliased {
    pub value: String,
}

pub fn json() -> Api {
    generate_api!(instantiate: Create, query: Query)
}

pub fn cosmwasm() -> CwApi {
    generate_api!(schema_backend: "cw_schema", instantiate: Create)
}

pub fn schema_files() {
    write_api!(instantiate: Create, query: Query);
}

#[cw_serde]
#[derive(QueryResponses)]
#[query_responses(nested)]
#[serde(untagged)]
pub enum Combined {
    Standard(Query),
}

fn uses_nested_queries<T: QueryResponses>() {}
const _: fn() = uses_nested_queries::<Combined>;

#[cw_serde]
#[derive(QueryResponses)]
pub enum Choice<A, B = u32> {
    #[returns(bool)]
    Compare { left: A, right: B },
}

const _: fn() = uses_nested_queries::<Choice<u64>>;
