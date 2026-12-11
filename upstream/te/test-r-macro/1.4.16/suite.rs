use test_r::core::{DynamicTestRegistration, TestProperties};

test_r::enable!();

#[test_r::tag(smoke)]
#[test_r::timeout("2s")]
mod smoke_tests {
    #[test_r::test]
    #[test_r::flaky(3)]
    fn retries() {}

    #[test_r::test]
    #[test_r::non_flaky(3)]
    fn runs_repeatedly() {}
}

struct Mode;

#[test_r::test_dep(tagged_as = "fast")]
fn fast_mode() -> Mode {
    Mode
}

test_r::define_matrix_dimension!(modes: Mode -> "fast");

mod integration {
    use super::Mode;

    #[test_r::test]
    fn mode_is_available(_mode: &Mode) {}
}
test_r::tag_suite!(integration, integration);
test_r::timeout_suite!(integration, 500);
test_r::sequential_suite!(integration);
test_r::matrix_suite!(integration, modes, Mode);

#[test_r::test_dep(scope = Shared, tagged_as = "primary")]
fn label() -> String {
    "test".to_owned()
}

#[test_r::test_gen]
fn dynamic(registry: &mut DynamicTestRegistration) {
    test_r::add_test!(
        registry,
        "dynamic sample",
        TestProperties::default(),
        || { assert!(true) }
    );
}
