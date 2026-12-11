use oy::InteractiveRoot;

#[derive(oy::Interactive, oy::PartialDebug)]
pub struct Row {
    pub label: String,
}

#[oy::Methods]
impl Row {
    pub fn count(&self) -> usize {
        self.label.len()
    }
}

#[derive(InteractiveRoot)]
pub struct Root {
    pub row: Row,
}

#[oy::Function]
pub fn count() -> usize {
    3
}
