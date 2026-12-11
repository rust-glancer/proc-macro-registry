#[actix_rt::main]
pub async fn start() -> u32 {
    7
}

#[requiem_macros::test]
#[test]
async fn checks() {
    assert_eq!(async { 5 }.await, 5);
}
