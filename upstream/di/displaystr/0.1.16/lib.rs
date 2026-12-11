use displaystr::display;

#[display(doc)]
pub enum Error {
    Gone = "gone",
    Invalid { field: u32 } = "invalid {field}",
    Pair(u32, String) = ("bad {_0}: {}", _1),
}

pub fn describe(error: Error) -> String {
    error.to_string()
}
