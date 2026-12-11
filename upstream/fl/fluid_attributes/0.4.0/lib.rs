use fluid::core::prelude::{AssertionImpl, Drop, ShouldImpl};
use fluid::prelude::*;

#[derive(Drop)]
pub struct FixtureAssertion {
    pub active: bool,
}

impl AssertionImpl for FixtureAssertion {
    type Left = ();

    fn failure_message(&mut self) -> Option<String> {
        None
    }

    fn consume_as_should(self) -> ShouldImpl<Self::Left> {
        unimplemented!()
    }

    fn should_mut(&mut self) -> &mut ShouldImpl<Self::Left> {
        unimplemented!()
    }
}

#[fact]
fn simple() {
    assert_eq!(2 + 2, 4);
}

#[theory]
#[case(1)]
#[case(2)]
fn positive(number: u32) {
    assert!(number > 0);
}

#[derive(Default)]
pub struct Session;

#[session]
impl Session {
    #[fact]
    fn starts(&self) {
        assert!(true);
    }
}
