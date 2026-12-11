use oso::PolarClass;

#[derive(Clone, PolarClass)]
#[polar(class_name = "Doc")]
pub struct Record {
    #[polar(attribute)]
    pub name: String,
}

#[derive(Clone, PolarClass)]
pub enum Status {
    Ready,
    Busy,
}

pub fn class() -> oso::Class {
    Record::get_polar_class()
}
