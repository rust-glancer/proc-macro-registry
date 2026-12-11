use arora_types::{
    AroraType,
    record::Version,
    ty::low::Type,
    value::{ConversionError, Value},
};

#[derive(AroraType)]
#[arora(name = "example/Message", version = "2.0.0")]
pub struct Message {
    #[arora(keyvalue)]
    metadata: Value,
}

#[derive(AroraType)]
#[arora(id = "0a0a0a0a-0000-4000-8000-000000000001")]
pub enum State {
    #[arora(id = "0a0a0a0a-0000-4000-8000-000000000002")]
    Ready,
}

pub fn schema() -> (Type, Version) {
    (Message::arora_type(), Message::arora_type_version())
}

pub fn convert(state: State) -> Result<State, ConversionError> {
    let value: Value = state.into();
    value.try_into()
}
