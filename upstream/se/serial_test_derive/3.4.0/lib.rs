#[cfg(test)]
mod tests {
    use serial_test as renamed;

    #[test]
    #[renamed::serial(state, network, inner_attrs = [allow(unused_variables)], crate = renamed)]
    fn serial() {
        let value = 42u8;
    }

    #[test]
    #[renamed::parallel(state, crate = renamed)]
    fn parallel() {}

    #[test]
    #[renamed::file_serial(transport, path => "serial-test-witness.lock", crate = renamed)]
    fn file_serial() {}

    #[test]
    #[renamed::file_parallel(transport, path => "serial-test-witness.lock", crate = renamed)]
    fn file_parallel() {}

    #[renamed::serial(shared, crate = renamed)]
    mod checks {
        use super::renamed;

        #[test]
        fn smoke() {}
    }

    #[renamed::file_parallel(path => "serial-test-module.lock", transport)]
    mod checks_file {
        #[test]
        fn smoke() {}
    }
}
