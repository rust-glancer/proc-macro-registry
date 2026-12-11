use facet::{Facet, on_error};

#[derive(Facet)]
pub struct Packet {
    #[facet(default = 17)]
    code: u32,
}

impl Packet {
    fn clear(&mut self) {
        self.code = 0;
    }

    #[on_error(self.clear())]
    pub fn inspect(&mut self) -> Result<u32, ()> {
        Ok(self.code)
    }

    #[on_error(self.clear())]
    pub fn inspect_mut(&mut self) -> Result<&mut Self, ()> {
        Ok(self)
    }
}

pub fn packet_shape() -> &'static facet::Shape {
    Packet::SHAPE
}

#[derive(Facet)]
pub struct Borrowed<'a>(pub &'a str);

#[derive(Facet)]
#[facet(crate = ::facet)]
pub struct Generic<T: Clone>(pub T);

pub const BORROWED: &facet::Shape = Borrowed::SHAPE;
pub const GENERIC: &facet::Shape = Generic::<u32>::SHAPE;
