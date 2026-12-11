mod records {
    #[visibility::make(pub)]
    pub(crate) struct Record {
        pub value: u32,
    }

    #[visibility::make(pub)]
    pub(crate) fn create(value: u32) -> Record {
        Record { value }
    }
}

pub use records::{create, Record};

#[visibility::make(pub)]
unsafe extern "C" fn process(code: u32) -> u32 {
    code
}
