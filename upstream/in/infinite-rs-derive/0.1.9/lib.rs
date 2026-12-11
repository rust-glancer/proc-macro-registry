use infinite_rs::tag::types::common_types::{FieldByteInteger, FieldWordInteger};

#[derive(infinite_rs::TagStructure)]
#[data(size(8))]
pub struct Header {
    #[data(offset(0))]
    pub kind: FieldByteInteger,
    #[data(offset(2))]
    pub count: FieldWordInteger,
}
