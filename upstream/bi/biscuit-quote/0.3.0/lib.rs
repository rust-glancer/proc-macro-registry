use biscuit_auth::{
    builder::{AuthorizerBuilder, BlockBuilder, Fact},
    macros::{authorizer, block, block_merge, fact},
};

pub fn access(path: &str) -> AuthorizerBuilder {
    authorizer!(
        r#"resource({path}); allow if resource({path});"#,
        path = path.to_string()
    )
}

pub fn item(path: &str) -> Fact {
    fact!("resource({path})", path = path.to_string())
}

pub fn block_with_file() -> BlockBuilder {
    block_merge!(block!(r#"resource("first");"#), r#"resource("second");"#)
}
