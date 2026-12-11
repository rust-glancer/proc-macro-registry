use pino_deref::{Deref, DerefMut};

#[derive(Deref, DerefMut)]
pub struct Name {
    text: String,
}

#[derive(Deref, DerefMut)]
pub struct Bytes(Vec<u8>);

pub fn update(name: &mut Name, bytes: &mut Bytes) {
    name.push('!');
    bytes.push(0);
}
