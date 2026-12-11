use extism_pdk::{host_fn, plugin_fn, shared_fn, FnResult, SharedFnResult};

#[host_fn("extism:host/example")]
extern "ExtismHost" {
    pub fn request(input: String) -> String;
    pub fn flush();
}

#[plugin_fn]
pub fn echo(input: String) -> FnResult<String> {
    Ok(input)
}

#[shared_fn]
pub fn label(text: String) -> SharedFnResult<String> {
    Ok(text)
}

#[shared_fn]
pub fn signal() -> SharedFnResult<()> {
    Ok(())
}
