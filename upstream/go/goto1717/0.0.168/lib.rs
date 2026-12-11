#[goto1717::inject]
pub fn calculate() -> u32 {
    let first = 2;
    first + 1
}

#[goto1717::inject_after_hello]
pub fn greet() {
    println!("hello");
    println!("next");
}

mod test_injection {
    #[goto1717::inject_tst(answer = 42)]
    fn inspected() {}
}

mod source_printer {
    #[goto1717::just_prnt]
    fn inspected() {}
}

#[goto1717::prnt_vars0]
fn local_print() {
    let value = 42;
}
