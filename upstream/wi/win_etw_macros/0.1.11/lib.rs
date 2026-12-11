use win_etw_macros::trace_logging_provider;

#[trace_logging_provider(
    name = "Example-Provider",
    guid = "01234567-89ab-cdef-0123-456789abcdef"
)]
pub trait Provider {
    #[event(id = 1)]
    fn update(count: u32, message: &str);
}

pub fn provider() -> Provider {
    Provider::null()
}
