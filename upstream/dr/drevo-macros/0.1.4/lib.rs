use drevo_macros::{Style, WidgetTrait, display};

pub struct Style<T>(T);

impl<T> Style<T> {
    pub fn set(&mut self, value: T) {
        self.0 = value;
    }
}

#[derive(Style)]
pub struct Panel {
    style: Style<u32>,
}

#[derive(WidgetTrait)]
pub struct Wrapper<T>(T);

pub struct Slots;

impl Slots {
    pub async fn set<I, T>(&mut self, _slot: I, child: T) -> std::io::Result<T> {
        Ok(child)
    }
}

pub async fn child(slots: &mut Slots) -> std::io::Result<u32> {
    Ok(display!(7))
}
