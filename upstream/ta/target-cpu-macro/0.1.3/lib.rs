use target_cpu_macro::{cpu_name, maybe_cpu_name};

pub fn target_cpu() -> &'static str {
    cpu_name!()
}

pub fn optional_target_cpu() -> Option<&'static str> {
    maybe_cpu_name!()
}
