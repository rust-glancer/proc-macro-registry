use hclog_macros::HCLog;

#[derive(HCLog, Copy, Clone, Debug, PartialEq)]
pub enum Channel {
    Main,
    Ui,
}
