use scientific_workflow::prelude::{
    ExecutionUnit, InitializationContext, MemberView, StateTime, SystemState, SystemStateSchema,
    UnitResult,
};

pub struct Counter {
    state: SystemState,
}

#[scientific_workflow::execution_unit("registry-counter")]
impl ExecutionUnit for Counter {
    type Constants = ();

    fn initialize(
        (): (),
        schema: &SystemStateSchema,
        _context: &InitializationContext,
    ) -> UnitResult<Self> {
        Ok(Self {
            state: schema.create_empty_state(StateTime::from_iteration(0)),
        })
    }

    fn member_count(&self) -> usize {
        1
    }

    fn member(&self, index: usize) -> Option<MemberView<'_>> {
        (index == 0).then(|| MemberView::new("counter", &self.state, None, Some(1)))
    }

    fn step(&mut self) -> UnitResult {
        self.state.advance_time(None)?;
        Ok(())
    }
}
