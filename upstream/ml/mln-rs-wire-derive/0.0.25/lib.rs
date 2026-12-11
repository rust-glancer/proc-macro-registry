use mln_wire::Wire;

#[derive(Default, Wire)]
#[wire(default)]
pub struct Entry {
    pub id: u32,
    #[wire(skip)]
    pub cached: u8,
}

pub fn check(entry: &Entry) -> (Result<Vec<u8>, String>, Result<Entry, mln_wire::Error>) {
    let output = mln_wire::to_vec(entry);
    let input = mln_wire::from_slice::<Entry>(output.as_deref().unwrap_or_default());
    (output, input)
}
