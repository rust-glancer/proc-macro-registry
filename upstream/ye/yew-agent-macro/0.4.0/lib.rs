use yew_agent::reactor::ReactorScope;

#[yew_agent::oneshot(Doubler)]
pub async fn double(input: i32) -> i32 {
    input * 2
}

#[yew_agent::reactor(Worker)]
pub async fn worker(_scope: ReactorScope<u32, String>) {}
