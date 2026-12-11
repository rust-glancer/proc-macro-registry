use juniper::{
    DefaultScalarValue, FromInputValue, GraphQLEnum, GraphQLInputObject, GraphQLObject,
    GraphQLType, InputValue, ToInputValue, graphql_object,
};

#[derive(GraphQLEnum)]
pub enum State {
    #[graphql(name = "BUSY")]
    Active,
    Idle,
}

pub struct Request;
impl juniper::Context for Request {}

fn default_limit() -> i32 {
    16
}

#[derive(GraphQLInputObject)]
#[graphql(context = Request)]
pub struct Input {
    #[graphql(default = default_limit())]
    pub limit: i32,
}

#[derive(GraphQLObject)]
#[graphql(scalar = DefaultScalarValue)]
pub struct Object {
    #[graphql(ignore)]
    pub count: usize,
    pub shown: i32,
}

pub struct Query;

#[graphql_object(context = Request)]
impl Query {
    pub fn count() -> i32 {
        1
    }
}

pub fn parse(value: &InputValue<DefaultScalarValue>) -> Result<State, String> {
    State::from_input_value(value)
}

pub fn encode(value: &Input) -> InputValue<DefaultScalarValue> {
    value.to_input_value()
}

pub fn query_name() -> Option<juniper::ArcStr> {
    <Query as GraphQLType<DefaultScalarValue>>::name(&())
}

#[derive(juniper::GraphQLUnion)]
#[graphql(scalar = DefaultScalarValue)]
pub enum ResultObject {
    Found(Object),
}

#[derive(juniper::GraphQLScalar)]
#[graphql(transparent)]
pub struct Counter(pub i32);

pub fn count_input(value: &Counter) -> InputValue<DefaultScalarValue> {
    value.to_input_value()
}
