#![allow(deprecated)]

use geekorm::prelude::*;

#[derive(Table, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Users {
    pub id: PrimaryKeyInteger,
    pub name: String,
}

#[derive(GeekTable, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Items {
    pub id: PrimaryKeyInteger,
}

#[derive(Data, Default, Clone)]
pub enum Role {
    #[default]
    Admin,
    #[geekorm(key = "staff")]
    Member,
}

#[derive(GeekValue, Default, Clone)]
pub enum Level {
    #[default]
    First,
}
