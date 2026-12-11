#[cfg(test)]
mod built_in {
    #[test_with::env(HAS_DATABASE, HAS_CERTIFICATE)]
    fn needs_services() {}

    #[test_with::no_env(CI)]
    fn not_in_ci() {}

    #[test_with::lock(SHARED_CONFIG, 5)]
    fn takes_turns() {}
}

mod synchronous {
    test_with::runner!(storage);

    #[test_with::module]
    mod storage {
        fn ignore_reason() -> Option<String> {
            None
        }

        #[test_with::runtime_ignore_if(ignore_reason)]
        fn custom_condition() {}

        #[test_with::runtime_file("Cargo.toml")]
        fn has_manifest() {}

        #[test_with::runtime_env(HAS_DATABASE)]
        fn needs_database() {}
    }
}

mod asynchronous {
    test_with::tokio_runner!(network);

    #[test_with::module]
    mod network {
        #[test_with::runtime_no_env(CI, OFFLINE)]
        async fn online_only() {}
    }
}
