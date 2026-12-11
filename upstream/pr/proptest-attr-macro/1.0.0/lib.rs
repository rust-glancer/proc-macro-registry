#[cfg(test)]
mod tests {
    use proptest_attr_macro::proptest;

    #[proptest]
    fn addition_is_commutative(left: u32, right: u32) {
        assert_eq!(left.wrapping_add(right), right.wrapping_add(left));
    }

    #[proptest]
    fn shifting_zero_bits_is_identity(value: u32) {
        assert_eq!(value.rotate_left(0), value);
    }
}
