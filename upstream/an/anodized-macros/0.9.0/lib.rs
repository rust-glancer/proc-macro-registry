const MINIMUM: u32 = 1;

#[anodized::spec(requires: value > MINIMUM, ensures: |result| result >= value)]
pub fn saturate(value: u32) -> u32 {
    value.saturating_add(1)
}
