use chicago_tdd_tools::{fixture, scaffold, tdd_test, TestBuilder};

#[derive(TestBuilder)]
pub struct User {
    pub name: String,
}

pub fn pending() -> ! {
    scaffold!(ticket = "ticket.md", test = "lib.rs")
}

#[tdd_test]
async fn validates_async_runner() {
    assert!(UserBuilder::new().with_name(String::new()).build().is_ok());
}

#[fixture]
fn constructs_fixture() {
    assert_eq!(2 + 2, 4);
}
