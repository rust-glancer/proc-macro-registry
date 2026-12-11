use dsl_kit::{DslNode, IdGen, NodeId};
use dsl_kit_check::{CheckProgram, DslCheck as _};
use dsl_kit_core::DslExec as _;
use dsl_kit_macros::{DslBuild, DslCheck, DslDump, DslExec, DslSchema};
use dsl_kit_parse::{BuildError, DslBuild as _, DslDump as _, ParseTree};
use dsl_kit_schema::{DslSchema as _, NodeSchema};

#[derive(DslNode, DslBuild, DslCheck, DslDump, DslExec, DslSchema)]
pub enum Ast {
    #[dsl_exec(value)]
    Number { id: NodeId, value: i64 },
}

pub fn describe() -> (NodeSchema, CheckProgram) {
    (Ast::schema(), Ast::check_program())
}

pub fn round_trip(tree: &ParseTree, ids: &IdGen) -> Result<(ParseTree, Option<i64>), BuildError> {
    let node = Ast::from_parse_tree(tree, ids)?;
    Ok((node.to_parse_tree()?, node.exec_literal()))
}
