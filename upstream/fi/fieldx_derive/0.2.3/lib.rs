use fieldx::fxstruct;

fn initial_count() -> u32 {
    4
}

#[fxstruct(get, get_mut, set)]
pub struct Form {
    name: String,
    #[fieldx(get(copy), default(initial_count()))]
    count: u32,
    #[fieldx(skip)]
    internal: bool,
}

pub fn plain() -> (String, u32) {
    let mut form = Form::new();
    form.set_name(String::from("sample"));
    *form.name_mut() = String::from("changed");
    assert_eq!(Form::default().count(), 4);
    (form.name().clone(), form.count())
}
