pub struct Row {
    pub count: u32,
    pub label: String,
}

pub fn fields(row: &mut Row) -> (&mut u32, &mut String) {
    deborrow::deborrow!(row: count, label)
}
