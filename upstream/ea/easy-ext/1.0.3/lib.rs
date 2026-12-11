#[easy_ext::ext(StrExt)]
pub impl str {
    fn size(&self) -> usize {
        self.len()
    }

    fn prefixed(&self, prefix: &str) -> bool {
        self.starts_with(prefix)
    }
}

#[easy_ext::ext(ResultExt)]
pub impl<T, E> Result<T, E> {
    fn err_into<U>(self) -> Result<T, U>
    where
        E: Into<U>,
    {
        self.map_err(Into::into)
    }
}

pub fn check_length(input: &str) -> usize {
    input.size()
}

pub struct Record;

#[easy_ext::ext(RecordExt)]
pub impl Record {
    const LIMIT: u32 = 7;
    type Value = u32;

    fn value(&self) -> Self::Value {
        Self::LIMIT
    }
}

pub const LIMIT: <Record as RecordExt>::Value = Record::LIMIT;
