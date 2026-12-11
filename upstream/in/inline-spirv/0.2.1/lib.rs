pub const INLINE: &[u32] = inline_spirv::inline_spirv!(
    r#"OpCapability Shader
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main"
OpExecutionMode %main LocalSize 1 1 1
%void = OpTypeVoid
%function = OpTypeFunction %void
%main = OpFunction %void None %function
%entry = OpLabel
OpReturn
OpFunctionEnd
"#,
    spvasm,
    comp
);
pub const INCLUDED: &[u32] = inline_spirv::include_spirv!("compute.spvasm", spvasm, comp);
