use ambient_profiling_procmacros::function;

#[function]
pub fn total(left: u32, right: u32) -> u32 {
    left + right
}
