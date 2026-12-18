use strum::{EnumCount, EnumIter, IntoEnumIterator};

#[derive(EnumCount, EnumIter)]
pub enum Color {
    Red,
    #[strum(disabled)]
    Hidden,
    Blue,
}

pub fn colors() -> ColorIter {
    Color::iter()
}

pub fn check() {
    let iter = colors();
    assert_eq!(iter.clone().len(), 2);
    assert!(matches!(iter.clone().next_back(), Some(Color::Blue)));
    assert_eq!(Color::COUNT, 2);
    let _ = format!("{iter:?}");
    fn fused(_: impl std::iter::FusedIterator<Item = Color>) {}
    fused(iter);
}

#[derive(
    strum::FromRepr,
    strum::Display,
    strum::AsRefStr,
    strum::IntoStaticStr,
    strum::VariantNames,
    strum::VariantArray,
)]
#[repr(u16)]
#[strum(const_into_str)]
#[strum(serialize_all = "snake_case")]
pub enum Level {
    Low = 2,
    #[strum(serialize = "high")]
    High,
}

#[derive(strum::EnumString)]
pub enum Entry {
    Start,
    #[strum(default)]
    Unknown(String),
}

pub const LOW: Option<Level> = Level::from_repr(2);

pub fn strings(level: Level) {
    let _: &str = level.as_ref();
    let _: &'static str = (&level).into();
    let _: String = level.to_string();
    let _: &'static str = level.into();
    let _: &'static [&'static str] = <Level as strum::VariantNames>::VARIANTS;
    let _: &'static [Level] = <Level as strum::VariantArray>::VARIANTS;
    let entry = Entry::try_from("other");
    let _: Result<Entry, strum::ParseError> = entry;
    let _: Result<Entry, strum::ParseError> = "Start".parse();
}

pub const HIGH: &str = Level::High.into_str();

pub struct Invalid;

fn invalid(_: &str) -> Invalid {
    Invalid
}

#[derive(strum::EnumString)]
#[strum(parse_err_ty = Invalid, parse_err_fn = invalid)]
pub enum Flag {
    On,
    Off,
}

pub fn flag(input: &str) -> Result<Flag, Invalid> {
    Flag::try_from(input)
}

#[derive(strum::EnumIs, strum::EnumTryAs)]
pub enum Reply<T> {
    OldPair(u16, T),
    Done,
    Record {
        value: u16,
    },
    #[strum(disabled)]
    Hidden(u16),
}

pub fn access(mut reply: Reply<String>) {
    let _: bool = reply.is_done();
    let fields = reply.try_as_old_pair_ref();
    let _: Option<(&u16, &String)> = fields;
    let _: Option<(&mut u16, &mut String)> = reply.try_as_old_pair_mut();
    let _: Option<(u16, String)> = reply.try_as_old_pair();
}
