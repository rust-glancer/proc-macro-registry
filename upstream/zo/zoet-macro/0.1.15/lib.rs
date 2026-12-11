use zoet::zoet;

pub struct Count(u32);

#[zoet(Default)]
fn empty() -> Count {
    Count(0)
}

#[zoet(From)]
fn from_unsigned(value: u32) -> Count {
    Count(value)
}

pub struct Cursor<'a>(&'a [u8]);

#[zoet]
impl<'a> Cursor<'a> {
    #[zoet(Iterator)]
    fn pull(&mut self) -> Option<&'a u8> {
        let (first, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(first)
    }
}

pub struct Text(String);

#[zoet]
impl Text {
    #[zoet(Deref)]
    fn text(&self) -> &str {
        &self.0
    }
}
