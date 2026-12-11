#![allow(dead_code)]

use async_graphql::{
    ComplexObject, CustomDirective, Description, Directive, Enum, InputObject, InputValueResult,
    Interface, MergedObject, MergedSubscription, NewType, Object, OneofObject, Scalar, ScalarType,
    SimpleObject, Subscription, TypeDirective, Union, Value,
};

#[derive(SimpleObject)]
#[graphql(complex)]
struct Pet {
    name: String,
    #[graphql(owned)]
    count: i32,
    #[graphql(skip)]
    private: u64,
}

#[ComplexObject]
impl Pet {
    async fn age(&self) -> i32 {
        1
    }
}

#[derive(InputObject)]
struct Filter {
    #[graphql(default = 1)]
    limit: i32,
}

#[derive(OneofObject)]
enum Lookup {
    Number(i32),
    Name(String),
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
enum Color {
    Red,
    Blue,
}

#[derive(Description)]
/// Describes an item.
struct Described;

#[derive(NewType)]
struct Score(i32);

#[derive(Default)]
struct Query;

#[Object(name = "RootQuery")]
impl Query {
    async fn value(&self) -> i32 {
        1
    }
}

#[derive(Default)]
struct Extra;

#[Object]
impl Extra {
    async fn extra(&self) -> bool {
        true
    }
}

#[derive(Interface)]
#[graphql(field(name = "value", ty = "i32"))]
enum Common {
    Query(Query),
}

#[derive(Union)]
enum ResultItem {
    Query(Query),
    Pet(Pet),
}

#[derive(MergedObject)]
struct Root(Query, Extra);

#[derive(Default)]
struct Stream;

#[Subscription]
impl Stream {
    async fn values(&self) -> impl async_graphql::futures_util::Stream<Item = i32> {
        async_graphql::futures_util::stream::iter([1, 2])
    }
}

#[derive(MergedSubscription)]
struct Events(Stream);

struct Distance(i32);

#[Scalar]
impl ScalarType for Distance {
    fn parse(value: Value) -> InputValueResult<Self> {
        <i32 as ScalarType>::parse(value)
            .map(Self)
            .map_err(async_graphql::InputValueError::propagate)
    }

    fn to_value(&self) -> Value {
        <i32 as ScalarType>::to_value(&self.0)
    }
}

struct PassDirective;

impl CustomDirective for PassDirective {}

#[Directive(location = "Field")]
fn passthrough() -> impl CustomDirective {
    PassDirective
}

#[TypeDirective(location = "Object")]
fn label(text: String) {}

fn typed_outputs() {
    fn input<T: async_graphql::InputType>() {}
    fn output<T: async_graphql::OutputType>() {}
    input::<Filter>();
    input::<Lookup>();
    input::<Color>();
    input::<Distance>();
    output::<Pet>();
    output::<Color>();
    output::<Common>();
    output::<ResultItem>();
    let _ = Score::from(1);
    let _: ResultItem = Query.into();
    let _: Common = Query.into();
    let _ = Described::description();
    let _ = label::apply("example".to_string());
    let _ = async_graphql::Schema::build(
        Root(Query, Extra),
        async_graphql::EmptyMutation,
        Events(Stream),
    )
    .directive(passthrough);
}

fn has_container<T: async_graphql::resolver_utils::ContainerType>() {}

const _: fn() = has_container::<Query>;
const _: fn() = has_container::<Pet>;
