#[derive(wary::Wary, wary::AsRef)]
pub struct Inputs {
    #[validate(length(1..))]
    pub label: String,
    #[as_ref(skip)]
    pub count: u8,
}

pub fn label(value: &Inputs) -> &String {
    wary::AsRef::<String>::as_ref(value)
}
