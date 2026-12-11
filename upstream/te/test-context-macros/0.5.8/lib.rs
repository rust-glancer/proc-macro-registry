#[cfg(test)]
mod tests {
    use test_context::{TestContext, test_context};

    struct Value<T>(T);

    impl TestContext for Value<u8> {
        fn setup() -> Self {
            Self(4)
        }
    }

    #[test_context(Value<u8>)]
    #[test]
    fn borrowed(value: &mut Value<u8>) {
        assert_eq!(value.0, 4);
    }

    #[test_context(skip_teardown, Value<u8>)]
    #[test]
    fn owned(value: Value<u8>) {
        assert_eq!(value.0, 4);
    }
}
