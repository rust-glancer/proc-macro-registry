use sim_macros::{sim_codec, sim_macro, sim_number_domain, sim_site};

pub fn decode() {}
pub fn encode() {}
pub fn expand() {}
pub fn parse() {}
pub fn add() {}
pub fn realize() {}

#[sim_codec(symbol = "demo:codec", decode = "decode", encode = "encode")]
pub fn codec_marker() {}

#[sim_macro(symbol = "demo:macro", expand = "expand")]
pub fn macro_marker() {}

#[sim_number_domain(
    symbol = "demo:number",
    parse = "parse",
    encode = "encode",
    add = "add"
)]
pub fn number_marker() {}

#[sim_site(symbol = "demo:site", realize = "realize")]
pub fn site_marker() {}
