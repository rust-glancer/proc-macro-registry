use concat_strs_derive::concat_strs;

pub fn formatted(label: &str) -> String {
    concat_strs!("[", 'λ', 42, label.trim(), "]")
}

pub fn empty() -> String {
    concat_strs!()
}

pub fn wrapped(label: &str) -> String {
    concat_strs!("[", label.trim(), "]")
}
