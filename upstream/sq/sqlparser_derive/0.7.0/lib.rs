use core::ops::ControlFlow;

use sqlparser::ast::{Expr, Visitor, VisitorMut};
use sqlparser_derive::{Visit, VisitMut};

#[derive(Visit, VisitMut)]
pub struct Root {
    #[visit(with = "visit_expr")]
    pub expr: Expr,
}

pub fn visit<V: Visitor>(root: &Root, visitor: &mut V) -> ControlFlow<V::Break> {
    sqlparser::ast::Visit::visit(root, visitor)
}

pub fn visit_mut<V: VisitorMut>(root: &mut Root, visitor: &mut V) -> ControlFlow<V::Break> {
    sqlparser::ast::VisitMut::visit(root, visitor)
}

sqlparser::derive_dialect!(
    LocalDialect,
    sqlparser::dialect::GenericDialect,
    preserve_type_id = true,
    overrides = { supports_filter_during_aggregation = true }
);

pub fn dialect() -> impl sqlparser::dialect::Dialect {
    LocalDialect::new()
}

#[derive(Visit, VisitMut)]
pub struct Generic<T>(pub T)
where
    T: Clone;

fn visitor_traits<T: sqlparser::ast::Visit + sqlparser::ast::VisitMut>() {}

const _: fn() = visitor_traits::<Generic<Expr>>;
