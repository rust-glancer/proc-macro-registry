#![allow(dead_code)]

#[derive(tarantool::msgpack::Encode, tarantool::msgpack::Decode)]
#[encode(as_map)]
pub struct Record {
    number: u32,
}

#[tarantool::proc]
pub fn add(left: i32, right: i32) -> i32 {
    left + right
}

#[tarantool::test]
async fn smoke() {
    std::future::ready(()).await;
}
