#[derive(struple::Struple)]
pub struct Entry<T> {
    pub name: String,
    pub value: T,
}

#[derive(struple::Struple)]
pub struct Pair(pub u8, pub String);

#[derive(struple::Struple)]
pub struct Marker;
