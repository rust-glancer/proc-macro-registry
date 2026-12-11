#![cfg(test)]

fn before() {}

fn after() {}

#[lazin_test::lazin_test(before: (before), after: (after))]
fn check() {
    lazin_test::lazin_assert!(true);
    lazin_test::lazin_assert_eq!(2, 2);
    lazin_test::lazin_assert_ne!(2, 1);
}
