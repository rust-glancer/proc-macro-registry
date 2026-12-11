pub mod logging {
    #[derive(Clone, Copy)]
    pub enum Level {
        Trace,
    }

    pub struct Logger;

    pub static LOGGER_INSTANCE: Logger = Logger;

    impl Logger {
        pub fn write_log_fmt(&self, _level: Level, _message: std::fmt::Arguments<'_>) {}
    }

    pub fn trace_context<T>(_level: Level) -> Option<(u64, &'static str)> {
        None
    }
}

use logging::Level;

pub struct Counter {
    pub count: u32,
}

impl Counter {
    #[kameleoon_trace_logging::trace_method(Level::Trace, skip(self, retval))]
    pub fn count(&self) -> u32 {
        self.count
    }

    #[kameleoon_trace_logging::trace_method(Level::Trace, skip(self, retval))]
    pub async fn async_count(&self) -> u32 {
        std::future::ready(self.count).await
    }
}
