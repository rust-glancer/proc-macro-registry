pub fn browser_console() {
    weblog::console_clear!();
    weblog::console_count!("label");
    weblog::console_count_reset!("label");
    weblog::console_time!("label");
    weblog::console_time_end!("label");
    weblog::console_time_stamp!("label");
    weblog::console_assert!(true, "message", 9);
    weblog::console_time_log!("work", "message", 9);
    weblog::console_debug!("message", 9);
    weblog::console_dir!("message", 9);
    weblog::console_dirxml!("message", 9);
    weblog::console_error!("message", 9);
    weblog::console_exception!("message", 9);
    weblog::console_info!("message", 9);
    weblog::console_log!("message", 9);
    weblog::console_table!("message", 9);
    weblog::console_trace!("message", 9);
    weblog::console_warn!("message", 9);
}
