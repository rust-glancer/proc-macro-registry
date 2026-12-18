#[cfg(test)]
mod tests {
    use multiplatform_test::multiplatform_test;

    #[multiplatform_test]
    fn basic() {
        assert_eq!(1 + 1, 2);
    }

    #[multiplatform_test(tokio)]
    async fn runtime() {
        let value = async { 42 }.await;
        assert_eq!(value, 42);
    }

    #[multiplatform_test(test, env_logging)]
    fn logging() {
        assert_eq!(2 + 2, 4);
    }
}
