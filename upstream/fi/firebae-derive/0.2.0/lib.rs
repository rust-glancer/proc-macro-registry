#[derive(firebae_derive::AsFirebaseMap)]
pub struct Notice {
    pub count: u32,
    pub subject: Option<String>,
    pub tag: std::option::Option<String>,
}

#[derive(firebae_derive::AsFirebaseMap)]
pub struct Payload<T, U> {
    pub value: T,
    pub optional: Option<U>,
}
