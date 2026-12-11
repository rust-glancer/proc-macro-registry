use thruster::{
    async_middleware, context_state, json_request, m, middleware, middleware_fn,
    parser::middleware_traits::MiddlewareTuple, BasicContext, BasicHyperContext, MiddlewareNext,
    MiddlewareResult,
};

#[context_state]
pub struct State(pub String, u64);

#[middleware_fn]
async fn first(
    context: BasicContext,
    next: MiddlewareNext<BasicContext>,
) -> MiddlewareResult<BasicContext> {
    next(context).await
}

#[middleware]
async fn second(
    context: BasicContext,
    next: MiddlewareNext<BasicContext>,
) -> MiddlewareResult<BasicContext> {
    next(context).await
}

#[json_request]
pub async fn parsed(
    value: String,
    mut context: BasicHyperContext,
    next: MiddlewareNext<BasicHyperContext>,
) -> MiddlewareResult<BasicHyperContext> {
    let _ = value;
    next(context).await
}

pub fn chain() -> MiddlewareTuple<BasicContext> {
    m!(first, second)
}

#[allow(deprecated)]
pub fn legacy_chain() -> MiddlewareTuple<BasicContext> {
    async_middleware!(chain = [first, second])
}
