#![cfg(target_os = "linux")]

use iced_exwlshell_macros::{to_exwlshell_message, to_layer_message, to_sessionlock_message};

#[to_exwlshell_message]
pub enum WindowMessage {
    Refresh,
}

#[to_layer_message(multi)]
pub enum MultiLayerMessage {
    Refresh,
}

#[to_layer_message]
pub enum LayerMessage {
    Refresh,
}

#[to_sessionlock_message]
pub enum LockMessage {
    Refresh,
}
