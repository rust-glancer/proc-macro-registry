#[cfg(test)]
#[debugger_test::debugger_test(debugger = "cdb", commands = "g", expected_statements = "")]
fn probe() {
    std::hint::black_box(2_u32);
}
