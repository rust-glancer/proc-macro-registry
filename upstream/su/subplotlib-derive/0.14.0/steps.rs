#[derive(Debug, Default)]
struct Counter;

impl ContextElement for Counter {}

#[step]
#[context(Counter)]
fn check_context(context: &ScenarioContext) {
    context.with(|_: &Counter| Ok(()), false)?;
}
