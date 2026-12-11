use cntryl_stress::{stress, StressContext, StressResult};

#[stress]
pub fn typical(_ctx: &mut StressContext) {}

#[stress(tier = 1, name = "hot", role = "diagnostic", max_ns_per_op = 25)]
pub fn hot(_ctx: &mut StressContext) -> StressResult {
    Ok(())
}

#[stress(tier = 5, runtime = "tokio-multi")]
pub async fn asynchronous(_ctx: &mut StressContext) -> StressResult {
    Ok(())
}

mod harness {
    cntryl_stress::stress_main!();
}
