use cosmwasm_std as runtime;
use runtime::{entry_point, DepsMut, Empty, Env, Response, StdResult};

const CONTRACT_VERSION: u64 = 2;

#[entry_point(crate = "crate::runtime")]
#[migrate_version(CONTRACT_VERSION)]
pub fn migrate(_deps: DepsMut<'_>, _env: Env, _msg: Empty) -> StdResult<Response> {
    Ok(Response::new())
}
