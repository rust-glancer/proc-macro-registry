use arcly_http::prelude::{Inject, Injectable, Module};

#[Injectable]
pub struct Repo;

#[Injectable]
pub struct Service {
    repo: Inject<Repo>,
    count: u32,
}

#[Module(providers(Repo, Service))]
pub struct App;
