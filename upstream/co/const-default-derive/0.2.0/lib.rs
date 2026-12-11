use const_default::ConstDefault;

#[derive(ConstDefault)]
pub struct Color {
    pub red: u8,
    pub offset: i16,
}

#[derive(ConstDefault)]
pub struct Outer<T = u8>
where
    T: Copy,
{
    pub value: Option<T>,
}

#[derive(ConstDefault)]
pub struct Limits(pub u32, pub i16);

#[derive(ConstDefault)]
pub struct Tag;

pub const COLOR: Color = Color::DEFAULT;
pub const OUTER: Outer = Outer::DEFAULT;
pub const LIMITS: Limits = Limits::DEFAULT;
pub const TAG: Tag = Tag::DEFAULT;
