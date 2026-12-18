use enum_rotate::EnumRotate;

#[derive(EnumRotate)]
#[iteration_order(Scan, Report, Idle)]
pub enum Work {
    Idle,
    Scan,
    Report,
}

pub fn after(work: &Work) -> Work {
    work.next()
}
