#[cfg(test)]
mod tests {
    use matrix_sdk_test_macros::async_test;

    #[async_test]
    async fn test_basic() {
        assert_eq!(value().await, 3);
    }

    #[async_test]
    async fn test_result() -> Result<(), &'static str> {
        assert_eq!(value().await, 3);
        Ok(())
    }

    async fn value() -> u32 {
        3
    }
}
