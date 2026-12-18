use core::marker::PhantomData;
use schemars::{JsonSchema as SchemaDerive, JsonSchema_repr as IntSchema, Schema, SchemaGenerator};

fn payload_schema(generator: &mut SchemaGenerator) -> Schema {
    bool::json_schema(generator)
}

fn sample() -> u8 {
    10
}

fn rewrite(schema: &mut Schema) {
    schema.insert("x-example".into(), true.into());
}

#[derive(SchemaDerive)]
#[schemars(inline, transform = rewrite, default = "reply_default")]
pub struct Reply {
    #[schemars(with = "u8", example = sample(), default = "code_default")]
    pub code: String,
    #[schemars(schema_with = "payload_schema")]
    pub data: String,
}

#[derive(SchemaDerive)]
#[schemars(bound = "")]
pub struct Wrapper<T>(PhantomData<T>)
where
    T: Clone;

#[derive(IntSchema)]
#[repr(i8)]
pub enum Code {
    Missing = -1,
    Ok,
}

#[test]
fn callers_can_use_the_schema_trait() {
    #[derive(Clone)]
    struct NoSchema;

    fn register<T: schemars::JsonSchema>() {
        let mut generator = SchemaGenerator::default();
        let _: Schema = T::json_schema(&mut generator);
        let _: std::borrow::Cow<'static, str> = T::schema_name();
        let _: std::borrow::Cow<'static, str> = T::schema_id();
    }

    register::<Reply>();
    register::<Wrapper<NoSchema>>();
    register::<Code>();
}

fn reply_default() -> Reply {
    Reply {
        code: code_default(),
        data: String::new(),
    }
}

fn code_default() -> String {
    sample().to_string()
}

pub struct Extensions;

#[derive(SchemaDerive)]
pub struct Request<M = String, P = String, X = Extensions> {
    pub method: M,
    pub params: Option<P>,
    #[schemars(skip)]
    pub extensions: X,
}

#[derive(SchemaDerive)]
pub enum Message<R, N>
where
    R: Clone,
{
    Request(Request<R>),
    Notify(N),
}

pub fn request_schema(generator: &mut SchemaGenerator) -> Schema {
    Request::<String, u32, Extensions>::json_schema(generator)
}
