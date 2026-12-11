use saphir::prelude::*;

pub struct Allow;

#[guard]
impl Allow {
    async fn validate(&self, request: Request) -> Result<Request, u16> {
        Ok(request)
    }
}

pub struct Forward;

#[middleware]
impl Forward {
    async fn next(
        &self,
        ctx: HttpContext,
        chain: &dyn MiddlewareChain,
    ) -> Result<HttpContext, SaphirError> {
        chain.next(ctx).await
    }
}

pub struct Users;

#[controller(name = "users", version = 1, prefix = "api")]
impl Users {
    #[get("/")]
    pub async fn list(&self, _req: Request) -> (u16, String) {
        (200, String::new())
    }
}

#[openapi(mime = "json", name = "UserList")]
pub struct UserList {
    pub count: u64,
}
