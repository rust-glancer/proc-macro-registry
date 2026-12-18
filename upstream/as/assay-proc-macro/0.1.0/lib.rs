#[cfg(test)]
mod tests {
    use assay::assay;

    fn before() {}

    fn after() {}

    #[assay(setup = before(), env = [("ASSAY_WITNESS", "ready")], teardown = after())]
    fn isolated() {
        assert_eq!(std::env::var("ASSAY_WITNESS")?, "ready");
    }

    #[assay]
    async fn asynchronous() {
        let value = async { 7 }.await;
        assert_eq!(value, 7);
    }
}
