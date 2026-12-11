use dynamic_graphql::{
    App, Enum, InputObject, Mutation, MutationFields, MutationRoot, ResolvedObject,
    ResolvedObjectFields, SimpleObject,
};

#[derive(SimpleObject)]
#[graphql(root)]
pub struct Query {
    pub answer: String,
}

#[derive(ResolvedObject)]
pub struct Status {
    pub value: u32,
}

#[ResolvedObjectFields]
impl Status {
    async fn value(&self) -> u32 {
        self.value
    }
}

#[derive(InputObject)]
pub struct Filter {
    pub cursor: Option<String>,
}

#[derive(Enum, Clone, Copy)]
pub enum Direction {
    Up,
    Down,
}

#[derive(MutationRoot)]
pub struct MutationQuery;

#[derive(Mutation)]
pub struct Update(MutationQuery);

#[MutationFields]
impl Update {
    async fn toggle() -> bool {
        true
    }
}

#[derive(App)]
pub struct Service(Query, MutationQuery, Update);
