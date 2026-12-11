use tpfs_log_event_procmacro::logging_event;

#[logging_event]
pub enum Event {
    Named { code: u32 },
    Tuple(String),
    Ready,
}
