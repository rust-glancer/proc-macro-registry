#![cfg(test)]

#[embassy_executor::task(pool_size = TWO)]
async fn action(input: u32) {
    std::hint::black_box(input);
}

const TWO: usize = 2;

mod startup {
    use embassy_executor::Spawner;

    #[embassy_executor::main]
    async fn launcher(spawner: Spawner) {
        spawner.spawn(super::action(7).unwrap());
    }

    #[test]
    fn entrypoint_returns_never() {
        let _: fn() -> ! = main;
    }
}

#[test]
fn task_preserves_its_argument_and_returns_a_spawn_result() {
    fn assert_token<S>(
        _: fn(u32) -> Result<embassy_executor::SpawnToken<S>, embassy_executor::SpawnError>,
    ) {
    }
    assert_token(action);
}

#[embassy_executor::task]
pub async fn run_forever() -> ! {
    loop {
        core::future::pending::<()>().await;
    }
}
