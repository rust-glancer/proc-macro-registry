use ic_db::design::prelude::*;

#[canister]
pub struct Application {}

#[store(canister = Application, key = "app.rows")]
pub struct Rows {}

#[entity(store = Rows, pk(field = "id"), fields(
    field(name = "id", value(item(prim = "Nat64")))
))]
pub struct Row {}

#[record(fields(field(name = "serial", value(item(prim = "Nat64")))))]
pub struct Record {}

#[newtype(item(prim = "Nat16"))]
pub struct Serial {}

#[list(item(prim = "Nat16"), max_items = 8)]
pub struct History {}

#[set(item(prim = "Nat64"), max_items = 8)]
pub struct Tags {}

#[map(key(prim = "Nat64"), value(item(prim = "Nat16")), max_items = 8)]
pub struct Table {}

#[enum_(variant(name = "Active"))]
pub struct Mode {}

pub fn check() -> (Row, Record, Serial, usize, Mode) {
    (
        Row { id: 5 },
        Record { serial: 5 },
        Serial(5),
        History(vec![5]).0.len(),
        Mode::Active,
    )
}
