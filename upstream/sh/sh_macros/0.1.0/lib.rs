pub use oxos::utils;

pub fn empty_script() -> Vec<oxos::exec::script::dsl::ShellIR> {
    oxos::exec::script::sh! {}
}
