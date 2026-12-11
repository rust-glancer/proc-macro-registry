use tsify::{declare, Tsify};

#[derive(Tsify)]
#[tsify(rename = "View")]
pub struct ViewModel<T> {
    #[tsify(type = "string")]
    pub value: T,
}

#[declare(rename = "Item")]
pub struct Model {
    pub key: String,
}

pub const VIEW: &str = ViewModel::<String>::DECL;
pub const ITEM: &str = Model::DECL;
