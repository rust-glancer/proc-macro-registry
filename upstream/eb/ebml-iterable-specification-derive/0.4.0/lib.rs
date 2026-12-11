use ebml_iterable::specs::{easy_ebml, ebml_specification, EbmlSpecification, Master, TagDataType};

#[ebml_specification]
#[derive(Clone)]
pub enum Example {
    #[id(0x01)]
    #[data_type(TagDataType::Master)]
    Root,
    #[id(0x100)]
    #[data_type(TagDataType::UnsignedInt)]
    #[doc_path(Root)]
    Count,
}

easy_ebml! {
    #[derive(Clone)]
    pub enum Shorthand {
        Root: Master = 0x01,
        Root/Count: UnsignedInt = 0x100,
    }
}

pub fn count(value: u64) -> Option<Example> {
    Example::get_unsigned_int_tag(0x100, value)
}

pub fn root() -> Option<Shorthand> {
    Shorthand::get_master_tag(0x01, Master::Start)
}
