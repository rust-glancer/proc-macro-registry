use poem_openapi::{
    ApiRequest, ApiResponse, Enum, Multipart, NewType, OAuthScopes, Object, OpenApi,
    OpenApiService, SecurityScheme, Tags, Union, Webhook,
    auth::Basic,
    payload::{Json, PlainText},
};
use poem_openapi_derive::ResponseContent;

#[derive(Object)]
pub struct Person {
    #[oai(default = "default_name")]
    pub name: String,
}

fn default_name() -> String {
    "guest".to_owned()
}

#[derive(Enum)]
#[oai(rename_all = "snake_case")]
pub enum Status {
    Pending,
    Active,
}

#[derive(Object)]
pub struct Group {
    pub size: u32,
}

#[derive(Union)]
pub enum Entry {
    Person(Person),
    Group(Group),
}

#[derive(NewType)]
#[oai(from_multipart = false)]
pub struct UserId(String);

#[derive(ApiRequest)]
pub enum Request {
    Person(Json<Person>),
    Plain(PlainText<String>),
}

#[derive(ResponseContent)]
pub enum Content {
    Person(Json<Person>),
    Plain(PlainText<String>),
}

#[derive(ApiResponse)]
pub enum Response {
    #[oai(status = 200)]
    Found(Content),
    #[oai(status = 404)]
    Missing,
}

#[derive(Multipart)]
pub struct Form {
    pub name: String,
}

#[derive(Tags)]
pub enum Topic {
    People,
}

#[derive(OAuthScopes)]
pub enum Scope {
    Read,
}

#[derive(SecurityScheme)]
#[oai(ty = "basic")]
pub struct Login(Basic);

pub struct Api;

#[OpenApi]
impl Api {
    #[oai(path = "/greet", method = "get")]
    async fn greet(&self) -> PlainText<String> {
        PlainText("hello".to_owned())
    }
}

#[Webhook]
pub trait Hooks: Sync {
    #[oai(name = "events", method = "post")]
    fn event(&self, event: Json<Person>);
}

pub fn service() -> OpenApiService<Api, &'static dyn Hooks> {
    OpenApiService::new(Api, "Witness", "1.0").webhooks::<&dyn Hooks>()
}
