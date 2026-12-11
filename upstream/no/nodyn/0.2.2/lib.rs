nodyn::nodyn! {
    #[derive(Debug)]
    pub enum Value {
        Number(i32),
        Text(String),
    }
    impl TryInto;
}

nodyn::nodyn! {
    pub enum Document {
        Identifier(u64),
        Contents(Vec<u8>),
    }
    impl introspection;
}

pub fn value(number: i32) -> Result<i32, &'static str> {
    i32::try_from(Value::from(number))
}

pub fn document_count() -> usize {
    Document::count()
}
