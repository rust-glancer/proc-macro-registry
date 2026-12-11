#[cfg(test)]
mod tests {
    use drink::{
        minimal::MinimalSandbox,
        session::{ContractBundle, Session},
        DrinkResult,
    };

    #[drink::test(sandbox = MinimalSandbox)]
    fn session(_session: Session<MinimalSandbox>) {}

    #[drink::contract_bundle_provider]
    enum Bundle {}

    fn open(bundle: Bundle) -> DrinkResult<ContractBundle> {
        bundle.bundle()
    }
}
