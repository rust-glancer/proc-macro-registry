#[derive(guinea_macros::Event)]
pub struct Changed(pub u32);

#[derive(guinea_macros::Request)]
#[request(reply = Option<String>)]
pub struct Lookup(pub u32);

guinea_macros::feature! {
    pub Events { feeds { Changed } }
}

guinea_macros::plugin! {
    pub Settings { provides { std::path::PathBuf } }
}
