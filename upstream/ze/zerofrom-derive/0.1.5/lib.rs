use zerofrom::ZeroFrom;

#[derive(ZeroFrom)]
pub struct Text<'a>(pub &'a str);

#[derive(Copy, Clone, ZeroFrom)]
pub struct Pair<L, R>(pub L, pub R);

#[derive(Clone, ZeroFrom)]
pub enum Message<T> {
    Empty,
    Value(T, #[zerofrom(clone)] String),
}

pub fn borrow<'b, 'a>(source: &'b Text<'a>) -> Text<'b> {
    Text::zero_from(source)
}
