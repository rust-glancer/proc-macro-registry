use temporalio_common::fsm_trait::{StateMachine, TransitionResult};
use temporalio_macros::fsm as machine;
use temporalio_workflow::{
    WorkflowContext, WorkflowResult, workflow as workflow_decl, workflow_methods as methods,
};

#[workflow_decl]
#[derive(Default)]
pub struct Counter;

#[methods]
impl Counter {
    #[run(name = "sample-counter")]
    pub async fn run(_ctx: &mut WorkflowContext<Self>, value: u32) -> WorkflowResult<u32> {
        Ok(value + 1)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Idle;

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Finished;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Command {}

machine! {
    pub name Simple; command Command; error Infallible;
    Idle --(Start, on_start) --> Finished;
}

use std::convert::Infallible;

impl Idle {
    fn on_start(&self) -> SimpleTransition<Finished> {
        TransitionResult::ok(vec![], Finished)
    }
}

#[test]
fn generated_workflow_and_state_machine_items_are_available() {
    use temporalio_workflow::common::WorkflowDefinition;

    fn assert_definition<W: WorkflowDefinition<Input = u32, Output = u32>>() {}
    assert_definition::<Counter>();
    assert_eq!(Counter::name(), "sample-counter");

    let mut simple = Simple::from_parts(SimpleState::Idle(Idle), ());
    simple.on_event(SimpleEvents::Start).unwrap();
    assert!(simple.has_reached_final_state());
}
