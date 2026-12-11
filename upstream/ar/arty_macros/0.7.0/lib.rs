use arty::task::Context;

#[arty::main(workers = 2, monitor = disabled, panic = ignore)]
pub async fn answer(ctx: Context) -> u32 {
    let _ = ctx.scheduler();
    42
}

pub fn call_synchronous_entry() -> u32 {
    answer()
}

#[arty::test(workers = all)]
async fn synchronous_test(ctx: Context) {
    let _ = ctx.scheduler();
}

#[arty::test]
async fn controlled_test(ctx: Context, clock: arty::time::ClockControl) {
    let _ = (ctx.scheduler(), clock);
}
