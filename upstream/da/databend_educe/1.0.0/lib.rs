use databend_educe::Educe;

#[derive(Educe)]
#[educe(PartialEq, Eq, Hash, Debug, Clone)]
pub struct Model {
    pub active: u8,
    #[educe(PartialEq(ignore), Hash(ignore), Debug(ignore))]
    pub hidden: String,
}

#[derive(Educe)]
#[educe(Clone)]
pub struct Data {
    #[educe(Clone(method(copy_value)))]
    pub value: String,
}

fn copy_value(value: &str) -> String {
    value.to_owned()
}

#[derive(Educe)]
#[educe(Default(new))]
pub struct DefaultData {
    #[educe(Default(expression = make_id()))]
    pub id: u32,
    #[educe(Default = 7)]
    pub count: u8,
}

fn make_id() -> u32 {
    1
}

#[derive(Educe)]
#[educe(Deref, DerefMut)]
pub struct Wrapper<T> {
    pub marker: bool,
    #[educe(Deref, DerefMut)]
    pub value: T,
}

#[derive(Educe)]
#[educe(Into(u16))]
pub struct Number(pub u8);

#[derive(Educe)]
#[educe(Ord, PartialOrd, Eq, PartialEq, Copy, Clone)]
pub struct Key {
    pub high: u8,
    pub low: u8,
}
