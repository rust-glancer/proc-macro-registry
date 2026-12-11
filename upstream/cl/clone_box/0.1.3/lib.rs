use clone_box::clone_box;

#[clone_box]
pub trait Read<T> {
    fn read(&self) -> T;
}

#[derive(Clone)]
pub struct Number(pub u32);

#[clone_box]
impl Read<u32> for Number {
    fn read(&self) -> u32 {
        self.0
    }
}

pub fn clone_reader(value: Number) -> Box<dyn Read<u32>> {
    let reader: Box<dyn Read<u32>> = value.into();
    reader.clone()
}
