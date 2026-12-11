#[nio::main(worker_threads = 2)]
pub async fn run() -> u32 {
    async { 42 }.await
}

#[nio::test]
async fn validates_result() {
    assert_eq!(async { 42 }.await, 42);
}
