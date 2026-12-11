use fory::{
    ForyEnum as WireEnum, ForyRow as WireRow, ForyStruct as WireRecord, ForyUnion as WireUnion,
    UnknownCase,
};

#[derive(WireRecord)]
#[fory(generate_default)]
pub struct Reading {
    count: u32,
    #[fory(skip)]
    annotation: String,
}

pub struct External {
    value: u32,
}

#[derive(WireRecord)]
#[fory(target = External)]
pub struct ExternalSerializer {
    value: u32,
}

#[derive(WireEnum, Default)]
pub enum State {
    #[default]
    Idle,
    Active,
}

#[derive(WireUnion)]
pub enum Event {
    #[fory(default)]
    Idle,
    Count(u32),
    #[fory(unknown)]
    Unknown(UnknownCase),
}

#[derive(WireRow)]
pub struct Ledger {
    pub id: i64,
    pub label: String,
    pub(crate) rank: Option<i32>,
}

#[test]
fn derives_expose_object_serializer_traits_and_borrowed_row_views() -> Result<(), fory::Error> {
    fn object_serializer<S: fory::StructSerializer<Target = T>, T>() {}
    object_serializer::<Reading, Reading>();
    object_serializer::<ExternalSerializer, External>();
    object_serializer::<State, State>();
    object_serializer::<Event, Event>();
    assert_eq!(Reading::default().count, 0);

    let bytes = fory::to_row(&Ledger {
        id: 7,
        label: String::from("report"),
        rank: Some(3),
    })?;
    let view: LedgerRowView<'_> = fory::from_row::<Ledger>(&bytes)?;
    assert_eq!(view.id()?, 7);
    assert_eq!(view.label()?, "report");
    assert_eq!(view.rank()?, Some(3));
    Ok(())
}
