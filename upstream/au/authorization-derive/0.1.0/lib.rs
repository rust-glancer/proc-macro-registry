use base64::{engine::general_purpose, Engine};
use reqt::prelude::{
    Api, ApiBuilder, Authorization, FilterRule, RangeRule, RequestPagination, Result, SortRule,
};
use reqwest::Client;

#[derive(reqt::Authorization)]
pub struct Open {}

#[derive(reqt::Bearer)]
#[pagination(RequestPagination)]
pub struct Token {
    secret: String,
}

#[derive(reqt::ApiKey)]
pub struct Key {
    key: String,
}

#[derive(reqt::Basic)]
pub struct Login {
    login: String,
    password: String,
}
