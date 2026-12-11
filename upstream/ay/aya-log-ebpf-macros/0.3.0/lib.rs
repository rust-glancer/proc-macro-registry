use aya_log_ebpf::{debug, error, info, log, trace, warn};

pub fn event(context: (), count: u32) {
    error!(&context, "error {}", count);
    warn!(&context, "warning {}", count);
    info!(&context, target: "fixture", "info {}", count);
    debug!(&context, "debug {}", count);
    trace!(&context, "trace {}", count);
    log!(
        &context,
        aya_log_ebpf::macro_support::Level::Info,
        "dynamic {}",
        count
    );
}
