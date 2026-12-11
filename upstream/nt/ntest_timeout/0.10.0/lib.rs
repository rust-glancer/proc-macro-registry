#[cfg(test)]
mod tests {
    use ntest::timeout as with_deadline;

    #[test]
    #[with_deadline(1_000)]
    fn quick() -> Result<(), String> {
        Ok(())
    }

    #[test]
    #[with_deadline(10_000, abort)]
    fn quick_with_abort_option() {
        assert_eq!(2 + 2, 4);
    }
}
