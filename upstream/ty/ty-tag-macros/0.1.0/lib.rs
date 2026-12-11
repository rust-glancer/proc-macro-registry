pub struct Record;

#[ty_tag::tag]
pub type RecordTag = Record;

#[ty_tag::tag(remote)]
pub type TextTag = String;
