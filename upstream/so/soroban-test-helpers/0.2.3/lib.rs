#[cfg(test)]
mod tests {
    use soroban_sdk::{testutils::Address as _, Address, Env};

    #[soroban_test_helpers::test]
    fn transfer(context: Env, source: Address, target: Address) {
        assert_ne!(source, target);
        let _ = context.ledger().sequence();
    }

    #[soroban_test_helpers::test]
    fn generated_environment(context: Env) -> Result<(), &'static str> {
        let _ = context.ledger().protocol_version();
        Ok(())
    }
}
