use tii_procmacro::qvalue_to_strs;

pub struct Quality(u16);

impl Quality {
    pub fn as_str(&self) -> &'static str {
        qvalue_to_strs!()
    }
}
