use swc_ecma_ast::{ModuleItem, Stmt};
use swc_ecma_transforms_base::perf::{Check, Parallel};
use swc_ecma_transforms_macros::{fast_path, parallel};
use swc_ecma_visit::{Visit, VisitMut, VisitMutWith};

#[derive(Default)]
pub struct Checker;

impl Visit for Checker {}

impl Check for Checker {
    fn should_handle(&self) -> bool {
        true
    }
}

pub struct FastPass;

#[fast_path(Checker)]
impl VisitMut for FastPass {}

pub struct ParallelPass;

impl Parallel for ParallelPass {
    fn create(&self) -> Self {
        Self
    }

    fn merge(&mut self, _other: Self) {}
}

#[parallel]
impl VisitMut for ParallelPass {}
