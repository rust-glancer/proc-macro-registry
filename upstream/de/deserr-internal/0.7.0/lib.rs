use deserr_internal::Deserr;

#[derive(Deserr)]
#[deserr(from(String) = make_label)]
pub struct Label(pub String);

fn make_label(value: String) -> Label {
    Label(value)
}

pub fn read(value: serde_json::Value) -> Result<Label, deserr::errors::JsonError> {
    deserr::deserialize(value)
}
