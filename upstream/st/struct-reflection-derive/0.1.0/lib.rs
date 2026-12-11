use struct_reflection::{StructReflection, StructReflectionHelper};

#[derive(StructReflection)]
pub struct Named {
    pub name: String,
    pub nested: Option<u32>,
}

#[derive(StructReflection)]
pub struct Tuple<T>(pub T)
where
    T: Clone;

#[derive(StructReflection)]
pub struct Unit;

pub fn columns() -> [Option<Vec<String>>; 3] {
    [
        Named::struct_reflection(),
        Tuple::<u32>::struct_reflection(),
        Unit::struct_reflection(),
    ]
}
