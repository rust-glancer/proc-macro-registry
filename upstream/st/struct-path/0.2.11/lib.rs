#![allow(dead_code)]

#[derive(struct_path::StructPath)]
pub struct User {
    pub account: Account,
    pub name: String,
    token: String,
}

pub struct Account {
    pub city: String,
}

pub const ADDRESS: &str = struct_path::path!(User::account.city);
pub const SEGMENTS: [&str; 2] = struct_path::path_segments!(User::account.city);
pub const SELECTED: [&str; 2] = struct_path::paths!(User::{ account.city, name });
pub const PUBLIC: [&str; 2] = struct_path::paths!(User::*);
