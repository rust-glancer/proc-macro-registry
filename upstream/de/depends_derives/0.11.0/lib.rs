use depends::{
    derives::{Operation, Value},
    Clean, HashValue, Named, NodeHash,
};

#[derive(Operation)]
pub struct Increase;

#[derive(Hash, Value)]
pub struct Current {
    pub reading: u32,
}

#[derive(Value)]
#[depends(custom_clean)]
pub struct Versioned {
    #[depends(hash)]
    pub version: u32,
    pub cached: bool,
}

impl Clean for Versioned {
    fn clean(&mut self) {
        self.cached = false;
    }
}

#[derive(Value)]
#[depends(unhashable)]
pub struct Transient;

pub fn hash(value: &Versioned) -> NodeHash {
    value.hash_value(&mut std::collections::hash_map::DefaultHasher::new())
}

pub fn operation() -> &'static str {
    Increase::name()
}
