repr_with_fallback::repr_with_fallback! {
    #[derive(Debug)]
    pub enum Status {
        Ready = 3,
        Closed = 8,
        Unknown(u16),
    }
}

pub fn convert(code: u16) -> (Status, u16) {
    (code.into(), Status::Closed.into())
}
