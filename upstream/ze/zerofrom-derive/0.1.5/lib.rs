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

#[derive(ZeroFrom)]
pub struct Slice<'data, T: Copy> {
    pub values: &'data T,
    #[zerofrom(clone)]
    pub fallback: T,
}

#[derive(ZeroFrom)]
pub enum Data<'data, T: Copy> {
    Values(Slice<'data, T>),
}

pub fn from_slice<'a, T: Copy>(data: &'a Data<'_, T>) -> Data<'a, T> {
    Data::zero_from(data)
}

#[derive(Clone, Copy, ZeroFrom)]
pub struct Record<K: Clone, V, Tag = u8>(pub K, pub V, pub Tag);
