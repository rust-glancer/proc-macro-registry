use magnus::{wrap, DataType, DataTypeFunctions, RClass, Ruby, TypedData};

#[derive(DataTypeFunctions, TypedData)]
#[magnus(class = "Counter")]
pub struct Counter(pub i64);

#[wrap(class = "Animal")]
pub enum Animal {
    #[magnus(class = "Cat")]
    Cat,
    Dog,
}

pub fn typed_data(ruby: &Ruby, animal: &Animal) -> (RClass, &'static DataType) {
    (Animal::class_for(ruby, animal), Counter::data_type())
}

#[magnus::init(name = "registry_witness")]
fn initialize(_: &Ruby) -> Result<(), magnus::Error> {
    Ok(())
}
