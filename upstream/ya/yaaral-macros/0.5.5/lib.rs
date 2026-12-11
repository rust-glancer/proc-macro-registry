#[yaaral::test]
async fn run(_rt: &impl yaaral::TaskInterface) -> Result<(), std::io::Error> {
    Ok(())
}

#[yaaral::test(runtimes(tokio))]
async fn selected() {}
