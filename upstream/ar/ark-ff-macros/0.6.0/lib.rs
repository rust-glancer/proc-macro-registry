use ark_ff::{MontConfig as Montgomery, SmallFp, SmallFpConfig as Small};
use ark_ff_macros::unroll_for_loops;

#[derive(Small)]
#[modulus = "17"]
#[generator = "3"]
pub struct SmallConfig;

#[derive(Montgomery)]
#[modulus = "31"]
#[generator = "3"]
#[small_subgroup_base = "3"]
#[small_subgroup_power = "1"]
pub struct WideConfig;

#[unroll_for_loops(2)]
pub fn sum() -> usize {
    let mut sum = 0;
    for i in 0usize..4 {
        sum += i;
    }
    sum
}

#[test]
fn callers_can_use_public_config_and_constructor() {
    fn needs_montgomery<T: ark_ff::MontConfig<1>>() {}
    needs_montgomery::<WideConfig>();
    const INITIAL: SmallFp<SmallConfig> = SmallConfig::from_u128(2);
    let mut value = INITIAL;
    SmallConfig::exit(&mut value);
    assert_eq!(sum(), 6);
}
