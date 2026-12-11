use sp_runtime::curve::PiecewiseLinear;

pallet_staking_reward_curve::build! {
    const REWARD: PiecewiseLinear<'static> = curve!(
        min_inflation: 0_025_000,
        max_inflation: 0_100_000,
        ideal_stake: 0_500_000,
        falloff: 0_050_000,
        max_piece_count: 40,
        test_precision: 0_005_000,
    );
}

pub fn reward(staked: u32, available: u32) -> u32 {
    REWARD.calculate_for_fraction_times_denominator(staked, available)
}
