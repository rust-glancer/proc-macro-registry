pub fn borrowed_wide() -> &'static windy::WStr {
    windy_macros::wstr!("copy")
}

pub fn borrowed_ansi() -> &'static windy::AStr<932> {
    windy_macros::astr_lossy!(932, "copy")
}

pub fn borrowed_acp() -> &'static windy::AStr<0> {
    windy_macros::acpstr!("copy")
}
