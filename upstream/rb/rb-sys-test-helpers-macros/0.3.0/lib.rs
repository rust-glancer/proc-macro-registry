#[rb_sys_test_helpers::ruby_test]
fn uses_vm() {
    assert_eq!(4 + 1, 5);
}

#[rb_sys_test_helpers::ruby_test(gc_stress)]
fn returns_result() -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}
