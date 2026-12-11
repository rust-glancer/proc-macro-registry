#[blvm_spec_lock::spec_locked(section = "6.1", function = "Value")]
#[blvm_spec_lock::requires(height < 100)]
#[blvm_spec_lock::ensures(result < 100)]
#[blvm_spec_lock::axiom(result == height)]
pub fn value(height: u32) -> u32 {
    height
}
