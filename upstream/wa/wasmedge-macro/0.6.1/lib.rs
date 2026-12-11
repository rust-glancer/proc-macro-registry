use wasmedge_sdk::{error::HostFuncError, Caller, WasmValue};

#[wasmedge_sdk::host_function]
pub fn echo(_caller: Caller, values: Vec<WasmValue>) -> Result<Vec<WasmValue>, HostFuncError> {
    Ok(values)
}

#[cfg(target_os = "linux")]
#[wasmedge_sdk::async_host_function]
pub async fn async_echo(
    _caller: Caller,
    values: Vec<WasmValue>,
) -> Result<Vec<WasmValue>, HostFuncError> {
    Ok(values)
}
