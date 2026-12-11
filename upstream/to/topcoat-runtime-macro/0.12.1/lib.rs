use topcoat::{
    Result,
    context::Cx,
    router::Route,
    runtime::{Expr, Surrogated, TypedProcedure, expr, procedure, record},
};

#[procedure("/api/double")]
pub async fn double(cx: &Cx, value: usize) -> Result<usize> {
    Ok(value * 2)
}

#[record]
pub struct Product {
    pub name: String,
    stock: usize,
}

pub fn assert_shapes(count: i64, product: Product) {
    fn require_procedure<T: Route + TypedProcedure<Args = (usize,), Output = usize>>(_: T) {}

    require_procedure(double);
    let _: Expr<i64> = expr!(count);
    let _ = (&product).into_surrogate();
    let _ = product.into_surrogate();
}
