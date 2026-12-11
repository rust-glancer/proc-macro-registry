#[derive(autoincrement::Incremental)]
pub struct Ticket(pub u16);

#[derive(autoincrement::AsyncIncremental)]
pub struct AtomicTicket(pub usize);
