use aws_smithy_runtime_api_macros::known_hooks;

pub const HOOKS: &[&str; 19] = known_hooks!();
const _: &'static str = HOOKS[18];

use aws_smithy_runtime_api::client::interceptors::{Intercept, OverriddenHooks, dyn_dispatch_hint};

#[derive(Debug)]
struct Probe;

#[dyn_dispatch_hint]
impl Intercept for Probe {
    fn name(&self) -> &'static str {
        "probe"
    }
}

pub fn flags() -> OverriddenHooks {
    Probe.overridden_hooks()
}
