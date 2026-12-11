pub trait SerializeStruct {
    fn serialize_struct_inner(&self) -> Vec<(String, String, String)>;
}

#[derive(strsermac::SerializeStruct)]
pub struct Message {
    pub count: u32,
    pub text: String,
}
