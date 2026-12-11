use set_field::SetField;

#[derive(SetField)]
pub struct Record {
    pub left: i32,
    pub right: i32,
    pub title: String,
}

#[derive(SetField)]
pub struct List {
    pub value: Vec<i32>,
}
