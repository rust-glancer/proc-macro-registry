#![cfg_attr(test, no_main)]

#[defmt_test::tests]
mod tests {
    #[test]
    fn first() {
        assert_eq!(1 + 1, 2);
    }

    #[test]
    fn second() -> Result<(), ()> {
        Ok(())
    }

    #[cfg(target_os = "none")]
    #[test]
    fn embedded_only() {
        assert!(true);
    }
}
