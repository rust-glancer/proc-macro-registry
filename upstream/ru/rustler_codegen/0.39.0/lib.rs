use rustler::{
    Decoder, Env, NifException, NifMap, NifRecord, NifResult, NifStruct, NifTaggedEnum, NifTuple,
    NifUnitEnum, NifUntaggedEnum, Term,
};

#[derive(NifException)]
#[module = "Example.Fault"]
pub struct Fault {
    pub detail: String,
}

#[derive(NifMap)]
#[rustler(encode)]
pub struct Map {
    pub value: i32,
}

#[derive(NifRecord)]
#[tag = "event"]
pub struct Event(pub u64);

#[derive(NifStruct)]
#[module = "Example.Name"]
#[rustler(decode)]
pub struct Name<'a> {
    pub value: &'a str,
}

#[derive(NifTaggedEnum)]
pub enum EventType {
    Ready,
    Count(u64),
}

#[derive(NifTuple)]
pub struct Pair(pub u64, pub bool);

#[derive(NifUnitEnum)]
pub enum State {
    Ready,
    Failed,
}

#[derive(NifUntaggedEnum)]
pub enum Value {
    Int(i64),
    Text(String),
}

pub fn decode_name<'a>(term: Term<'a>) -> NifResult<Name<'a>> {
    Name::decode(term)
}

fn load_module(_: Env<'_>, _: Term<'_>) -> bool {
    true
}

rustler::init!("Elixir.Example", load = load_module);

#[rustler::nif(name = "increment", schedule = "DirtyCpu")]
fn plus_one(value: i64) -> i64 {
    value + 1
}

pub struct Payload;

#[rustler::resource_impl(register = false)]
impl rustler::Resource for Payload {
    fn destructor(self, _: Env<'_>) {}
}
