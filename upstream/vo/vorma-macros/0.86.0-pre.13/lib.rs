use vorma::{TsGen, api_pattern, view_pattern};

view_pattern! {
    pub struct UserParams = "/users/:user_id" { user_id: u32 };
}

api_pattern! {
    pub struct UserApiParams = "/api/users/:user_id" { user_id: u32 };
}

#[derive(serde::Serialize, TsGen)]
pub struct ViewInfo {
    pub label: String,
}
