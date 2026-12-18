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

#[automock]
#[allow(async_fn_in_trait)]
pub trait Tasks {
    async fn save(&self, title: String) -> core::result::Result<i64, String>;
    async fn list(&self) -> core::result::Result<(), String>;
}

mockall::mock! {
    pub Cache {
        pub fn fetch(&self, id: u64) -> Option<Vec<u8>>;
    }
}

pub fn more_mocks() {
    let mut tasks = MockTasks::new();
    tasks
        .expect_save()
        .times(1)
        .with(mockall::predicate::eq(String::from("task")))
        .returning(|title| Ok(title.len() as i64));
    tasks.expect_list().return_const(Ok(()));
    let mut cache = MockCache::new();
    cache
        .expect_fetch()
        .withf(|id| *id == 42)
        .return_once(|_| Some(vec![1u8]));
    cache.expect_fetch().never();
}

pub struct Options {
    pub port: u16,
}

pub mod nested {
    #[mockall::automock]
    pub trait Connector: Send + Sync + 'static {
        /// Return the peer if the port is occupied.
        fn link(&self, remote: Box<Self>, options: super::Options) -> Option<Box<Self>>;
        fn close(&mut self);
        fn alive(&self) -> bool;
    }

    pub fn connect() {
        let mut connection = MockConnector::new();
        connection.expect_link().returning(|remote, opts| {
            (remote.alive() && opts.port != 0).then_some(remote)
        });
        connection.expect_close().returning(|| ());
    }
}

mockall::mock! {
    pub Peer {
        pub fn set(&self, remote: Option<(u8, Box<Self>)>);
    }
}

pub fn set_peer() {
    MockPeer::new().expect_set().returning(|_: Option<(u8, Box<MockPeer>)>| ());
}

#[mockall::automock]
pub trait Group: Sized {
    fn add(&self, peers: Vec<(String, Self)>);
}

pub fn add_peers() {
    MockGroup::new().expect_add().returning(|_: Vec<(String, MockGroup)>| ());
}
