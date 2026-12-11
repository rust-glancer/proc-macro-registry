use typeshare::typeshare;

#[typeshare]
#[derive(Clone)]
pub struct Message {
    #[typeshare(skip)]
    pub hidden: String,
    pub count: u32,
}

#[typeshare]
pub struct TupleMessage(#[typeshare(skip)] pub String, pub u32);

#[typeshare]
#[repr(u8)]
pub enum Mode {
    #[typeshare(skip)]
    Hidden = 1,
    Open = 2,
}

#[typeshare]
pub type MessageText = String;

pub fn modes() -> (u8, u8) {
    (Mode::Hidden as u8, Mode::Open as u8)
}

#[typeshare]
pub enum Event {
    Named {
        #[typeshare(skip)]
        count: u16,
    },
    Tuple(#[typeshare(skip)] u8),
}

pub fn event_count(event: Event) -> u16 {
    match event {
        Event::Named { count } => count,
        Event::Tuple(count) => count.into(),
    }
}
