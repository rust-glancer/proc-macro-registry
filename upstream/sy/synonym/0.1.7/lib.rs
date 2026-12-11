#[derive(synonym::Synonym)]
pub struct Key(u32);

#[derive(synonym::Synonym)]
#[synonym(skip(From), force(DerefMut))]
pub struct Label(String);

pub fn value(key: &Key) -> u32 {
    key.value()
}

pub fn label_value(label: &Label) -> &String {
    label.value()
}
