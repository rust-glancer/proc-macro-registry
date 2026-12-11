use helix_db::dsl::prelude::{ReadBatch, SourcePredicate, g, query, read_batch};

#[query]
pub fn find_user(name: String) -> ReadBatch {
    read_batch()
        .var_as("user", g().n_where(SourcePredicate::eq("username", name)))
        .returning(["user"])
}
