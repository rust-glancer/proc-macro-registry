use cenum::cenum;

#[cenum]
pub enum Code {
    Zero,
    Start = 7,
    Next,
}

#[cenum]
#[repr(i16)]
pub enum Sign {
    Below = -7,
    Above,
}

pub fn map() -> (u32, Option<Sign>) {
    (Code::Next.into_primitive(), Sign::from_primitive(-7))
}
