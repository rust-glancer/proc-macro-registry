use trillium_logger::client::{ClientLogFormatter, client_log_format};
use trillium_logger::{LogFormatter, log_format};

pub fn server_formatter() -> impl LogFormatter {
    log_format!("{method} {url} -> {status}")
}

pub fn client_formatter() -> impl ClientLogFormatter {
    client_log_format!("{status}")
}
