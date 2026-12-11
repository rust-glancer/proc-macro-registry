#[repr(u8)]
#[derive(surjective_enum::From)]
pub enum Priority {
    Low = 1,
    High,
}
