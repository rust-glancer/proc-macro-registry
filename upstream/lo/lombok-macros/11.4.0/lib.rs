use lombok_macros::{
    CustomDebug, Data, DisplayDebug, DisplayDebugFormat, Getter, GetterMut, New, Setter,
};

#[derive(Data, New, CustomDebug, DisplayDebug)]
pub struct Record {
    #[get(type(copy))]
    value: u32,
    #[new(skip)]
    #[debug(skip)]
    #[set(skip)]
    hidden: bool,
}

#[derive(Getter, GetterMut, Setter, CustomDebug, DisplayDebugFormat)]
pub struct Separate {
    #[get(type(clone))]
    #[set(type(Into<String>))]
    label: String,
}

pub fn increment(mut value: Record) -> Record {
    let new = value.get_value() + 1;
    value.set_value(new);
    value
}

#[derive(New)]
#[new(pub(crate))]
pub struct TupleRecord<T>(T, #[new(skip)] u8, bool);

pub fn tuple_record() -> TupleRecord<u32> {
    TupleRecord::new(8, true)
}
