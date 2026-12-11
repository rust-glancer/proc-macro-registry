use nexosim::model::{Model, SchedulableId, schedulable};

#[derive(nexosim::Message)]
pub struct Reset {
    pub counter: u64,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Timer {
    time: u64,
}

#[Model]
impl Timer {
    #[nexosim(schedulable)]
    pub async fn tick(&mut self) {
        self.time += 1;
    }
}

pub fn tick() -> &'static SchedulableId<Timer, ()> {
    schedulable!(Timer::tick)
}
