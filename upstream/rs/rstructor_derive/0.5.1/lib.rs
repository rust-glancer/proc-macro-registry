use rstructor::{Instructor, Schema, SchemaType};
use serde::{Deserialize, Serialize};

#[derive(Instructor, Deserialize, Serialize)]
#[llm(title = "Profile", validate = "check")]
pub struct Person {
    #[serde(rename(deserialize = "alias"))]
    pub name: String,
    pub age: Option<u32>,
}

fn check(_person: &Person) -> rstructor::Result<()> {
    Ok(())
}

pub fn describe() -> Schema {
    Person::schema()
}
