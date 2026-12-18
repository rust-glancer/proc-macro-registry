use leviso_cheat_test::{cheat_aware, cheat_canary, cheat_reviewed};

#[cheat_reviewed("checks both boundaries")]
#[test]
fn boundaries() {
    assert_eq!(0_u8.saturating_sub(1), 0);
}

#[cheat_aware(
    protects = "upper byte boundary",
    severity = "HIGH",
    ease = "EASY",
    cheats = ["test only interior values"],
    consequence = "upper bound regresses"
)]
#[test]
fn upper() {
    assert_eq!(u8::MAX.saturating_add(1), u8::MAX);
}

#[cheat_canary(bait = "looks redundant", tripwire = "check edge values")]
#[test]
fn three_ranges() {
    assert_eq!(u8::MIN, 0);
    assert_eq!(u8::MAX, 255);
}
