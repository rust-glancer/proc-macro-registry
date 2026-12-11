use waddling_errors::{primary, sequence};

primary! {
    pub enum Category { Missing, Denied }
}

sequence! {
    MISSING(1),
    DENIED(17),
}
