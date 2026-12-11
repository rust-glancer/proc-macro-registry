use eden_logger::{ctx_with_trace, log_debug, log_error, log_info, log_trace, log_warn};

pub fn report() {
    let context = ctx_with_trace!(());
    log_trace!(context, "starting");
    log_debug!(context, "working", pending = 2);
    log_info!(context, "complete");
    log_warn!(context, "delayed");
    log_error!(context, "unavailable");
}
