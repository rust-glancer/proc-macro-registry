assert_impl_trait::assert_impl!(String: Clone, u32: std::fmt::Display);
assert_impl_trait::assert_impl!(for<T: Clone> { Vec<T>: Clone });
assert_impl_trait::assert_impl!(dyn std::fmt::Debug:);
