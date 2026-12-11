pub struct Ctx;

impl coasys_juniper::Context for Ctx {}

pub struct Query;

#[coasys_juniper::graphql_object(context = Ctx)]
impl Query {
    fn ready(&self) -> bool {
        true
    }

    fn label(&self) -> String {
        String::from("query")
    }
}

#[derive(coasys_juniper::GraphQLEnum)]
#[graphql(rename_all = "none", name = "Status")]
pub enum State {
    Active,
    #[graphql(name = "PAUSED")]
    Paused,
}

#[derive(coasys_juniper::GraphQLInputObject)]
#[graphql(name = "Filter", context = Ctx)]
pub struct Search {
    #[graphql(default = 10)]
    pub limit: i32,
}
