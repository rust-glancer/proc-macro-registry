#[derive(data_classes::ToNext, data_classes::ToPrev)]
pub enum Way {
    North = 8,
    East = 42,
    South = 2,
}

#[data_classes::key]
pub struct Key<T>(pub T);

pub fn previous(way: Way) -> Way {
    data_classes::ToPrev::get_prev(&way)
}

#[data_classes_derive::default]
pub struct Preferences {
    #[default = 4]
    pub limit: u32,
    pub enabled: bool,
}
