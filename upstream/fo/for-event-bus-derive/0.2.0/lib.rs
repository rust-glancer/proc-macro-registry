use for_event_bus::{BusError, BusEvent, Event, Merge, ToWorker, Worker};

#[derive(Clone, Event)]
pub struct Open;

#[derive(Clone, Event)]
pub struct Close;

#[derive(Worker)]
pub struct Clock;

#[derive(Merge)]
pub enum Action {
    Open(Open),
    #[merge(skip)]
    Close(Close),
}

pub fn deliver() -> Result<(&'static str, String, Action), BusError> {
    let action = Action::merge(BusEvent::new(Close))?;
    Ok((Open::name(), Clock::name(), action))
}
