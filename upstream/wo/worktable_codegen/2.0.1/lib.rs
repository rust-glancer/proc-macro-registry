use worktable::prelude::MemStat;

worktable_codegen::runtimes! {
    query: tokio,
    maintenance: tokio,
}

#[derive(worktable_codegen::MemStat)]
pub struct Record {
    pub id: u32,
}
