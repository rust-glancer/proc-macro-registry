use momo::momo;

#[momo]
pub fn number(value: impl Into<u64>) -> u64 {
    value.into()
}

#[momo]
pub fn edit(mut value: impl AsMut<[u8]>) {
    value.as_mut()[0] = 1;
}

pub struct Check;

impl Check {
    #[momo]
    pub fn text(&self, value: impl AsRef<str>) -> usize {
        value.as_ref().len()
    }
}
