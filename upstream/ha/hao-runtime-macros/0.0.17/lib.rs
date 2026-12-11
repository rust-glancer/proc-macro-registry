mod corelib {
    hao_runtime_macros::bind! {
        framework = "System.Private.CoreLib",
        types = ["System.Text.StringBuilder"],
    }
}

pub fn text(
    runtime: &hao_runtime::Runtime,
) -> hao_runtime::Result<corelib::system::text::StringBuilder> {
    corelib::system::text::StringBuilder::new_str(runtime, "witness")
}
