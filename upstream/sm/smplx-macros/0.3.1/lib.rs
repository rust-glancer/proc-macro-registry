#[cfg(test)]
mod tests {
    use simplex::{TestContext, UnitMode, unit};

    #[unit]
    fn smoke(context: TestContext<UnitMode>) {
        drop(context);
    }
}
