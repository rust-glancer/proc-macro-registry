#[cfg(test)]
mod tests {
    use commonware_conformance::{Conformance, conformance_tests};

    struct Counter;

    impl Conformance for Counter {
        async fn commit(seed: u64) -> Vec<u8> {
            seed.to_le_bytes().to_vec()
        }
    }

    struct CodecConformance<T>(std::marker::PhantomData<T>);

    impl Conformance for CodecConformance<Vec<u8>> {
        async fn commit(seed: u64) -> Vec<u8> {
            seed.to_le_bytes().to_vec()
        }
    }

    conformance_tests!(Counter => 4);
    conformance_tests!(CodecConformance<Vec<u8>> => 4);
}
