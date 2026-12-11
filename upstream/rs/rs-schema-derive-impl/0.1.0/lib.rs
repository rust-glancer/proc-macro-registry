#[rs_schema_derive::trait_schema]
pub trait Counter {
    fn add(&self, value: u32) -> u32;
}

pub fn metadata() -> rs_schema::TraitSchema {
    Counter_schema()
}

#[rs_schema_derive::trait_schema(T = "ptr<f32>")]
pub trait GenericCounter<T: Copy>: Send {
    fn add(&self, value: T) -> T;
}

pub fn generic_metadata() -> rs_schema::TraitSchema {
    GenericCounter_schema()
}
