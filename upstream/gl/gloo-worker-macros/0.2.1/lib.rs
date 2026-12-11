#[gloo_worker::oneshot::oneshot(Sum)]
/// Sums all supplied values.
#[allow(unused_variables)]
pub async fn sum(values: Vec<u32>) -> u32 {
    values.into_iter().sum()
}

#[gloo_worker::reactor::reactor(Echo)]
pub async fn echo(scope: gloo_worker::reactor::ReactorScope<u32, u32>) {
    drop(scope);
}
