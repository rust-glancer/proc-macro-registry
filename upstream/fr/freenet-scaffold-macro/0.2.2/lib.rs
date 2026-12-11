use freenet_scaffold::composable;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Counter(u32);

impl freenet_scaffold::ComposableState for Counter {
    type ParentState = State;
    type Summary = u32;
    type Delta = u32;
    type Parameters = ();

    fn verify(&self, _parent_state: &State, _parameters: &()) -> Result<(), String> {
        Ok(())
    }

    fn summarize(&self, _parent_state: &State, _parameters: &()) -> u32 {
        self.0
    }

    fn delta(&self, _parent_state: &State, _parameters: &(), previous: &u32) -> Option<u32> {
        (self.0 != *previous).then_some(self.0)
    }

    fn apply_delta(
        &mut self,
        _parent_state: &State,
        _parameters: &(),
        delta: &Option<u32>,
    ) -> Result<(), String> {
        if let Some(value) = delta {
            self.0 = *value;
        }
        Ok(())
    }
}

#[composable(post_apply_delta = "after_apply")]
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct State {
    pub primary: Counter,
    pub secondary: Counter,
}

impl State {
    fn after_apply(&mut self, _parameters: &()) -> Result<(), String> {
        Ok(())
    }
}
