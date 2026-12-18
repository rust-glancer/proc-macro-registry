use dioxus_config_macro::{
    client, desktop, fullstack, liveview, mobile, native, server_only, ssr, web,
};

pub fn enabled_blocks() -> [usize; 9] {
    [
        server_only! { let value = 1; value },
        client! { 2 },
        web! { 3 },
        desktop! { 4 },
        native! { 5 },
        mobile! { 6 },
        fullstack! { 7 },
        ssr! { 8 },
        liveview! { 9 },
    ]
}
