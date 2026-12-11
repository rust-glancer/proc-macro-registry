use reflect_info_derive::{reflect_methods, ReflectInfo};

#[derive(ReflectInfo)]
#[reflect_methods_const("_REFLECT_METHODS_Entity")]
pub struct Entity {
    #[primary_key]
    pub id: u64,
}

#[reflect_methods]
impl Entity {
    pub fn get(&self) -> u64 {
        self.id
    }
}
