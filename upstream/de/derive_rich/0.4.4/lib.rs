use derive_rich::Rich;

#[derive(Rich)]
pub struct Form {
    #[rich(read(copy), write(option, ref_mut))]
    count: Option<u32>,
    #[rich(read(rename = enabled), value_fns = { enable = true })]
    active: bool,
    #[rich(write(style = compose))]
    label: String,
}

pub fn example() -> (Option<u32>, bool) {
    let mut state = Form {
        count: None,
        active: false,
        label: String::new(),
    }
    .enable()
    .and_label(|text| text + "ready");
    state.try_count(Some(4u32));
    (state.get_count(), *state.enabled())
}
