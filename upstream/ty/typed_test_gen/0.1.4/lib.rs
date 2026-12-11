#[cfg(test)]
mod tests {
    #[typed_test_gen::test_with(u32, String)]
    fn check<T>() {
        let value = Vec::<T>::new();
        assert!(value.is_empty());
    }

    const _: fn() = _specialized__check__u32_;
}
