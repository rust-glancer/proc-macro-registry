use gel_tokio::{ConfigDelta, GlobalsDelta, Queryable};

#[derive(Queryable)]
pub struct Contact {
    #[gel(rename = "displayName")]
    pub name: String,
    #[gel(json)]
    pub extra: serde_json::Value,
}

#[derive(Queryable)]
pub enum State {
    #[gel(rename = "ready")]
    Ready,
    Idle,
}

#[derive(Queryable, serde::Deserialize)]
#[gel(json)]
pub struct Settings {
    pub enabled: bool,
}

#[derive(GlobalsDelta)]
pub struct SessionGlobals {
    pub user_id: i64,
}

#[derive(ConfigDelta)]
pub struct RequestConfig {
    pub limit: i64,
}
