#[cfg(test)]
#[fluvio_future::test(should_panic(expected = "setup"), cfg(unix))]
async fn checks() {
    panic!("setup failed");
}

#[cfg(test)]
#[fluvio_future::test_async(ignore = "integration fixture")]
async fn fallible() -> std::io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod entry_point {
    #[fluvio_future::main_async]
    pub async fn main() -> std::io::Result<()> {
        async { Ok(()) }.await
    }

    #[test]
    fn runs_the_entry_point() {
        main().expect("entry point succeeds");
    }
}
