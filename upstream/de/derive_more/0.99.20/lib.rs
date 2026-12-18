use derive_more::{Constructor, Deref, DerefMut, Display as Show, From as Create, Into as Extract};

#[derive(Show, Create, Extract)]
pub struct Version(u8);

#[derive(Show, Create)]
pub enum Method {
    None,
    Password,
    Number(u8),
    #[from(ignore)]
    Private(u8),
    #[display(fmt = "{}.{}", major, minor)]
    Pair {
        major: u16,
        minor: u16,
    },
}

#[derive(Create, Show, Constructor)]
pub struct Value<T: Clone>(T);

#[derive(Create)]
#[from(forward)]
pub struct Label(String);

#[derive(Create, Extract)]
#[from(types(u8, u16))]
#[into(types(u64))]
pub struct Count(u32);

#[derive(Extract, Constructor)]
#[into(owned, ref, ref_mut)]
pub struct Pair {
    pub x: u32,
    pub y: u8,
    #[into(ignore)]
    pub hidden: bool,
}

#[derive(Constructor, Deref, DerefMut)]
pub struct Buffer<T> {
    #[deref(forward)]
    #[deref_mut(forward)]
    data: Box<T>,
    pub offset: usize,
}

#[derive(Constructor, Deref, DerefMut)]
pub struct Text(String);

pub fn protocol() -> String {
    let version = Version::from(5u8);
    let text = version.to_string();
    let raw: u8 = version.into();
    let method = Method::from(raw);
    let pair = Method::from((1u16, 2u16));
    let value: Value<u8> = Value::from(4);
    format!("{text} {method} {pair} {value}")
}

pub fn converted() -> u64 {
    let _ = Label::from("ready").0;
    let _: Count = 1u8.into();
    let _: Count = 3u32.into();
    let count = Count::from(2u16);
    count.into()
}

pub fn borrowed() -> (u32, u8) {
    let mut pair = Pair::new(4, 5, false);
    let (_, _): (&u32, &u8) = (&pair).into();
    let (_, y): (&mut u32, &mut u8) = (&mut pair).into();
    *y += 1;
    pair.into()
}

pub fn write() -> usize {
    let mut buffer = Buffer::new(Box::new(Text::new(String::new())), 0);
    buffer.push_str("hello");
    buffer.len()
}
