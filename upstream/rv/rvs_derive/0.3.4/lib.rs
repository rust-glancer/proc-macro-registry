use rvstruct::ValueStruct;

#[derive(ValueStruct)]
pub struct Name(::std::string::String);

#[derive(ValueStruct)]
pub struct Id(u64);

#[derive(Clone)]
pub struct Raw;

#[derive(ValueStruct)]
pub struct Hidden(Raw);

pub fn check() -> (String, String, Raw) {
    let name: Name = "Ada".parse().expect("String conversion is infallible");
    let id = Id::new(3);
    let hidden = Hidden::from(&Raw);
    (
        name.as_ref().to_owned(),
        id.to_string(),
        hidden.into_value(),
    )
}
