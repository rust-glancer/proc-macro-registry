use dreamvm::codec::{Decode as NativeDecode, Encode as NativeEncode};
use dreamvm::messaging::Request as NativeRequest;
use dreamvm_nif::{Decode, Encode, Request};

#[derive(Decode, Encode)]
#[term(tag = "pong")]
pub struct Pong;

#[derive(Decode, Encode, Request)]
#[reply(Pong)]
#[term(tag = "ping")]
pub struct Ping;

#[derive(NativeDecode, NativeEncode)]
#[term(tag = "native_pong")]
pub struct NativePong;

#[derive(NativeDecode, NativeEncode, NativeRequest)]
#[reply(NativePong)]
#[term(tag = "native_ping")]
pub struct NativePing;
