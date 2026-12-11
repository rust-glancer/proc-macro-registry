use cosmwasm_std::StdResult;
use cw_storage_plus::{
    IndexList, KeyDeserialize, Map, MultiIndex, NewTypeKey, index_list as indexes,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub rank: u32,
}

#[indexes(Record)]
pub struct RecordIndexes<'a> {
    pub rank: MultiIndex<'a, u32, Record, u64>,
}

pub fn count(indexes: &RecordIndexes<'_>) -> usize {
    indexes.get_indexes().count()
}

#[derive(NewTypeKey)]
pub struct UserKey(pub u64);

pub const USERS: Map<UserKey, Record> = Map::new("users");

pub fn decode_key(value: Vec<u8>) -> StdResult<UserKey> {
    UserKey::from_vec(value)
}
