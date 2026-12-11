#[derive(Debug)]
pub struct Span;

#[derive(get_field_by_type::GetFieldByType)]
#[get_field_by_type_target(Span)]
pub struct Child {
    pub position: Span,
    pub data: String,
}

#[derive(get_field_by_type::GetFieldByType)]
#[get_field_by_type_target(Span)]
pub enum Node {
    Child(Child),
    Imported { original: Span, from: u32 },
    Marker(u32, Span),
}
