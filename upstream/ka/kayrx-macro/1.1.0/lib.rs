mod karx {
    #[kayrx::main]
    async fn main() -> std::io::Result<()> {
        Ok(())
    }
}

mod futures {
    use kayrx::karx::futures::Runtime as _;

    #[kayrx::futures]
    async fn main() {}
}

#[kayrx::test]
async fn witness_test() {
    let value = async { 42 }.await;
    assert_eq!(value, 42);
}
