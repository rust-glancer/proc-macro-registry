use witgen::witgen;

#[witgen]
pub struct Query {
    pub name: String,
}

#[witgen]
pub enum ResultKind {
    Found,
    Missing,
}

#[witgen]
pub fn run(request: Query) -> ResultKind {
    if request.name.is_empty() {
        ResultKind::Missing
    } else {
        ResultKind::Found
    }
}
