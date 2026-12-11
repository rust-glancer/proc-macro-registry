#![cfg(windows)]

com_shim::com_shim!(
    struct Component {}
);
com_shim::com_shim!(
    struct Named {}
);
com_shim::com_shim!(struct Report: Component + Named {
    fn DisplayName() -> String,
});

pub fn name(report: &Report) -> com_shim::Result<String> {
    report.display_name()
}
