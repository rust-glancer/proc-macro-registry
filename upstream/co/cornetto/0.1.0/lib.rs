use cornetto::Cornetto;

#[derive(Cornetto)]
pub struct Options {
    #[cornetto(const, 8)]
    pub workers: u32,
    #[cornetto(mut, "default")]
    pub label: String,
    #[cornetto(mut, true)]
    pub enabled: bool,
}

pub fn selected_label() -> String {
    OPTIONS.label()
}

#[cfg(test)]
mod tests {
    use super::OPTIONS;

    #[test]
    fn can_reset_test_values() {
        OPTIONS._reset(String::from("example"), false);
    }
}
