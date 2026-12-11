use mockall::automock;

pub type Key = u16;
pub type Value = String;

#[automock(type Key = Key; type Value = Value;)]
pub trait Lookup {
    type Key;
    type Value;

    fn read(&self, input: Self::Key) -> Self::Value;
}

pub fn mock_lookup() -> impl Lookup<Key = Key, Value = Value> {
    let mut mock = MockLookup::new();
    mock.expect_read().returning(|key| key.to_string());
    mock
}

pub trait External {
    fn read(&self) -> u32;
}

#[automock(target = External)]
pub trait Local {
    fn read(&self) -> u32;
}

pub fn mock_external() -> impl External {
    MockExternal::new()
}

#[automock]
pub trait Search {
    fn find(&self, id: u16) -> String;
    fn count(&self) -> usize;
}

pub fn mock_search() -> impl Search {
    let mut mock = MockSearch::new();
    mock.expect_find().once().returning(|id| id.to_string());
    mock.expect_count().return_const(1usize);
    mock
}

mockall::mock! {
    pub Clock {
        pub fn elapsed(&self) -> u64;
        fn reset(&self, time: u64) -> bool;
    }
}

pub fn mock_clock() -> MockClock {
    let mut mock = MockClock::new();
    mock.expect_elapsed().return_const(1u64);
    mock.expect_reset().returning(|time| time == 0);
    mock
}
