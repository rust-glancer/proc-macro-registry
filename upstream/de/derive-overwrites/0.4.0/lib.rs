use derive_overwrites::{generate_overwrites, overwrite};

pub struct Label(String);

#[generate_overwrites(name = "Custom", passthrough)]
impl Label {
    pub fn name(&self) -> &str {
        &self.0
    }
}

pub struct Value(u32);

#[generate_overwrites(default = "skip")]
impl Value {
    #[overwrite]
    pub fn get(&self) -> u32 {
        self.0
    }
}

pub fn read(label: &Label) -> &str {
    <Label as Custom>::name(label)
}
