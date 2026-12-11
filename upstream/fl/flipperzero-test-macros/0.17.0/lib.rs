#![no_std]

#[flipperzero_test::tests]
mod checks {
    #[test]
    fn verifies() {
        assert_eq!(4 + 1, 5);
    }
}

flipperzero_test::tests_runner!(name = "Registry witness", [crate::checks]);
