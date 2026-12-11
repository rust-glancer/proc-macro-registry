#[derive(struct_patch::Patch)]
pub struct Item {
    pub count: u32,
    pub color: Option<String>,
    #[patch(skip)]
    pub raw: u64,
}

#[derive(struct_patch::Filler)]
pub struct Defaults {
    pub count: Option<u32>,
    pub names: Vec<String>,
}

#[derive(struct_patch::Substrate)]
pub struct Source {
    pub name: String,
    pub count: u32,
}

pub fn check_patch(value: &mut Item) {
    use struct_patch::Patch;
    value.apply(ItemPatch {
        count: Some(4),
        color: Some(None),
    });
}
