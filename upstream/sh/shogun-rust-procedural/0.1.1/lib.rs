use shogun::shogun::{Kernel, SGObject};

pub fn kernel(name: &'static str) -> Result<Kernel, String> {
    Kernel::new(name)
}

pub fn field(kernel: &Kernel, parameter: &'static str) -> Result<Box<dyn std::any::Any>, String> {
    kernel.get(parameter)
}
