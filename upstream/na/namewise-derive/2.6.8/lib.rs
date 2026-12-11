pub struct Source {
    pub value: u16,
}

#[derive(namewise::From)]
#[namewise_from(from_type = "Source")]
pub struct Larger {
    pub value: u32,
}

#[derive(namewise::TryFrom)]
#[namewise_try_from(try_from_type = "Larger")]
pub struct Smaller {
    pub value: u8,
}

#[derive(namewise::Into)]
#[namewise_into(into_type = "Larger")]
pub struct ToLarger {
    pub value: u16,
}
