use ufmt::{uDebug, uWrite};

#[derive(uDebug)]
pub struct Pair(u8, u8);

#[derive(uDebug)]
pub struct Buffer<const N: usize>;

#[derive(uDebug)]
pub enum Message<'a, T>
where
    T: Clone,
{
    Empty,
    Payload(&'a T),
}

pub fn write<W: uWrite>(writer: &mut W, input: u8) -> Result<(), W::Error> {
    ufmt::uwrite!(writer, "value {:x}", input,)?;
    let mut formatter = ufmt::Formatter::new(writer);
    ufmt::uwriteln!(formatter, "ready")
}
