use ra_ap_macros::extension;

#[extension(pub trait StrExt)]
impl str {
    /// Checks for a prefix.
    fn starts_text(&self, prefix: &str) -> bool {
        self.starts_with(prefix)
    }
}

#[extension(pub(crate) trait VecExt)]
impl<T> Vec<T> {
    fn is_nonempty(&self) -> bool {
        !self.is_empty()
    }

    fn entry_count(&self) -> usize {
        self.len()
    }
}

pub fn use_extensions(values: &Vec<u32>, text: &str) -> (bool, usize) {
    (
        values.is_nonempty() && text.starts_text("word"),
        values.entry_count(),
    )
}
