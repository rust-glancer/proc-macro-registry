#[cfg(test)]
#[generic_tests::define(attrs(tokio::test), copy_attrs(cfg, cfg_attr))]
mod tests {
    #[tokio::test]
    async fn default_value<T: Default>() {
        let _value = T::default();
    }

    #[instantiate_tests(<u8>)]
    mod bytes {}
}
