use std::marker::PhantomData;

mod text_writer {
    pub trait WriteJs {}
}

pub type Result = std::fmt::Result;

pub struct Emitter<'a, W, S>(PhantomData<(&'a (), W, S)>);

pub trait Node {
    fn emit_with<W, S>(&self, emitter: &mut Emitter<'_, W, S>) -> Result
    where
        W: text_writer::WriteJs,
        S: swc_common::SourceMapper + swc_ecma_ast::SourceMapperExt;
}

macro_rules! emit_node_inner {
    ($emitter:ident, true, $value:expr) => {{
        let _ = ($emitter, $value);
        Ok(())
    }};
}

pub struct Counter {
    value: u32,
}

#[swc_ecma_codegen_macros::node_impl]
impl MacroNode for Counter {
    fn emit(&mut self, emitter: &mut Macro) -> Result {
        emit!(self.value)
    }
}

pub enum Either {
    Left(Counter),
    Right(Counter),
}

#[swc_ecma_codegen_macros::node_impl]
impl MacroNode for Either {
    fn emit(&mut self, emitter: &mut Macro) -> Result {
        match self {
            Either::Left(node) => emit!(node),
            Either::Right(node) => emit!(node),
        }
    }
}

pub fn emit_either<W, S>(node: &Either, emitter: &mut Emitter<'_, W, S>) -> Result
where
    W: text_writer::WriteJs,
    S: swc_common::SourceMapper + swc_ecma_ast::SourceMapperExt,
{
    node.emit_with(emitter)
}
