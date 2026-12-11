use swc_core::ecma::ast::Program;
use swc_core::plugin::{metadata::TransformPluginProgramMetadata, plugin_transform};

#[plugin_transform]
pub fn transform(program: Program, _metadata: TransformPluginProgramMetadata) -> Program {
    program
}

pub fn check_emitter() -> impl swc_core::common::errors::Emitter {
    PluginDiagnosticsEmitter
}

pub fn check_entry_point() -> unsafe fn(*const u8, u32, u32, i32) -> u32 {
    __transform_plugin_process_impl
}
