#[runite::main]
async fn main() -> Result<(), std::io::Error> {
    let value = runite::select! { value = std::future::ready(2) => value };
    let _ = value;
    Ok(())
}

#[runite::test]
async fn check_runtime() -> std::io::Result<()> {
    Ok(())
}
