use taganak_orm::{GraphORM, GraphORMField};

#[derive(GraphORM, Debug, Clone, PartialEq, Eq)]
#[rdf(prefix(ns = "ex", iri = "https://example.org/"), rdf_type = "ex:Color")]
pub enum Color {
    #[rdf(rdf_type = "ex:Red")]
    Red,
    #[rdf(rdf_type = "ex:Green")]
    Green,
}

pub fn keep_traits<T: GraphORM + GraphORMField>(value: T) -> T {
    value
}

pub fn sample() -> Color {
    keep_traits(Color::Red)
}
