use fieldx_plus::fx_plus;

#[fx_plus(parent, sync(off))]
pub struct Local {
    value: u32,
}

#[fx_plus(parent, sync)]
pub struct Shared {
    value: u32,
}

pub fn weak_local(value: &Local) -> std::rc::Weak<Local> {
    fieldx_plus::Parent::__fxplus_myself_downgrade(value)
}

pub fn weak_shared(value: &Shared) -> std::sync::Weak<Shared> {
    fieldx_plus::Parent::__fxplus_myself_downgrade(value)
}
