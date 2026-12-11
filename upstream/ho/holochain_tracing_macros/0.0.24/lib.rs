pub fn value_and_location(value: u32) -> (u32, String) {
    let next = holochain_tracing_macros::autotrace_deep_block!({
        let next = value + 1;
        next
    });
    (next, holochain_tracing_macros::here!(()))
}
