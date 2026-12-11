use objekt_clonable::clonable;

#[clonable]
pub trait Read: Send + Clone + Sync {
    fn read(&self) -> u8;
}

#[derive(Clone)]
pub struct Number(pub u8);

impl Read for Number {
    fn read(&self) -> u8 {
        self.0
    }
}

pub fn duplicate(value: Number) -> Box<dyn Read> {
    let reader: Box<dyn Read> = Box::new(value);
    reader.clone()
}
