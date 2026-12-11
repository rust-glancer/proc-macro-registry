#[arch_lint::allow(no_sync_io, reason = "standalone command")]
pub fn cli() {}

mod default_check {
    arch_lint::check!();
}

mod baseline_check {
    arch_lint::check!(
        baseline = "arch.baseline.toml",
        fail_on = "warning",
        preset = "strict"
    );
}
