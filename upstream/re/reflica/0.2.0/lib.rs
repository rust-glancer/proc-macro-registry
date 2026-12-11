use reflica::reflica;

pub struct Wrapper {
    value: String,
}

#[reflica]
impl Wrapper {
    type Target = String;

    pub fn new(value: String) -> Self {
        Self { value }
    }

    fn deref(&self) -> &Self::Target {
        &self.value
    }

    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}

pub fn append(value: &mut Wrapper, text: &str) {
    let target: &mut String = value.as_mut();
    target.push_str(text);
}

pub struct Bytes(Vec<u8>);

#[reflica]
impl Bytes {
    fn deref(&self) -> &[u8] {
        &self.0
    }
}

pub fn read(value: &Bytes) -> &[u8] {
    value.as_ref()
}
