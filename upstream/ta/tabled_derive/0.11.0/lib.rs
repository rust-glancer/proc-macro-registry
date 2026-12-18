use tabled::Tabled as ToTable;

pub fn show(value: &i64) -> String {
    value.to_string()
}

#[derive(tabled::Tabled)]
pub struct Detail {
    pub title: String,
    pub count: usize,
}

#[derive(ToTable)]
pub struct Record {
    #[tabled(rename = "Identifier", display = "crate::show")]
    pub id: i64,
    #[tabled(skip)]
    pub local: Vec<i64>,
    #[tabled(inline("detail_"))]
    pub detail: Detail,
}

#[derive(ToTable)]
pub enum State {
    Empty,
    #[tabled(skip)]
    Ignored,
    #[tabled(inline)]
    Data {
        id: i64,
        title: String,
    },
}

const _: [(); 3] = [(); Record::LENGTH];
const _: [(); 3] = [(); State::LENGTH];

pub fn detail(id: &i32) -> Detail {
    Detail {
        title: id.to_string(),
        count: 0,
    }
}

#[derive(ToTable)]
pub struct Mapped(#[tabled(inline, map(Detail, "crate::detail"))] pub i32);

#[derive(ToTable)]
#[tabled(inline)]
pub enum InOneColumn {
    Ready,
    Closed,
}

const _: [(); 2] = [(); Mapped::LENGTH];
const _: [(); 1] = [(); InOneColumn::LENGTH];

pub struct Data(u32);

pub fn render(value: &Data) -> String {
    value.0.to_string()
}

#[derive(ToTable)]
#[tabled(display(Data, "crate::render"))]
pub struct WithDisplay {
    pub value: Data,
}

const _: [(); 1] = [(); WithDisplay::LENGTH];
