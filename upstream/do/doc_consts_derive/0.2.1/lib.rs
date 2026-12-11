#[derive(doc_consts::DocConsts)]
pub struct Options {
    /// Visible
    pub item: u8,
    pub hidden: usize,
}

pub const DESCRIPTION: &str = Options::get_docs().item;
