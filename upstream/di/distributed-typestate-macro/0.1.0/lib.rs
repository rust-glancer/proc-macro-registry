use dist_typestate::DistributedTypestate;

#[derive(DistributedTypestate)]
pub enum ServiceState {
    #[transition(start => Working)]
    Idle,
    Working,
}

pub fn state_markers() -> (ServiceStateIdle, ServiceStateWorking) {
    (ServiceStateIdle, ServiceStateWorking)
}
