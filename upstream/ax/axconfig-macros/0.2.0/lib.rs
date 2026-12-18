axconfig_macros::parse_configs!(
    r#"
enabled = true

[network]
port = 42
"#
);

axconfig_macros::include_configs!("board.toml");

pub fn check_config() -> (bool, usize, bool) {
    (ENABLED, network::PORT, BOARD_READY)
}
