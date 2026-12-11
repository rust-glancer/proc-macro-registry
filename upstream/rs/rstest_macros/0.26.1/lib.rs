#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rstest::{fixture, rstest as cases};

    const COUNT: usize = 3;

    #[fixture(value = fixture_count())]
    #[once]
    fn count(value: usize) -> usize {
        value
    }

    fn fixture_count() -> usize {
        COUNT
    }

    #[fixture]
    #[default(impl Iterator<Item = u8>)]
    fn numbers() -> std::vec::IntoIter<u8> {
        vec![1].into_iter()
    }

    #[test]
    fn default_fixture_type() {
        assert_eq!(numbers::default().collect::<Vec<_>>(), vec![1u8]);
    }

    fn timeout_limit() -> Duration {
        Duration::from_secs(2)
    }

    #[cases]
    #[timeout(timeout_limit())]
    #[case::filled(vec![1, 2, 3], COUNT)]
    #[case(Vec::new(), 0)]
    fn checks(#[case] data: Vec<u8>, #[case] expected: usize, count: &usize) {
        assert_eq!(data.len(), expected);
        assert_eq!(*count, COUNT);
    }

    #[cases(length, case::short(1), word => ["a", "b"])]
    #[trace]
    #[test_attr(test)]
    fn legacy_matrix(length: usize, word: &str) {
        assert_eq!(length, word.len());
    }
}

#[rstest::fixture]
pub fn quantity() -> usize {
    4
}

#[rstest::fixture]
pub fn increased(#[default(quantity())] units: usize) -> usize {
    units + 1
}

pub fn fixture_helpers() -> (usize, usize, usize) {
    (
        quantity::default(),
        increased::default(),
        increased::partial_1(2),
    )
}

#[rstest::rstest]
fn modern_value_parameters(#[values(1, 2)] units: usize) {
    assert!(units > 0);
}
