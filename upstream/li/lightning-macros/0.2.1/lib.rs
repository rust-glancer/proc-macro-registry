use lightning_macros::{maybe_async, maybe_await, xtest, xtest_inventory};

xtest_inventory!();

#[xtest(feature = "externalize-tests")]
pub fn checks_input() {
    assert_eq!(2 + 2, 4);
}

pub struct Store;

impl Store {
    #[maybe_async]
    pub fn read(&self) -> u32 {
        3
    }

    #[maybe_async]
    pub fn forward(&self) -> u32 {
        maybe_await!(self.read())
    }
}
