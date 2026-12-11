use enum2repr::EnumRepr;

#[derive(EnumRepr)]
#[repr(i16)]
pub enum Status {
    Missing = -1,
    Ready,
    End = 10,
}

pub fn round_trip(value: Status) -> Result<Status, &'static str> {
    Status::try_from(i16::from(value))
}
