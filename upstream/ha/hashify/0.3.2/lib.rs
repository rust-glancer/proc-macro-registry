pub fn lookup(key: &[u8], default: u8) -> (Option<&'static u8>, bool, u8) {
    (
        hashify::map!(key, u8, "first" => 1, "second" => 2),
        hashify::set!(key, "first", "second"),
        hashify::fnc_map!(key, "first" => 1, _ => default),
    )
}

pub fn lookup_ignore_case(key: &[u8], default: u8) -> (Option<&'static u8>, bool, u8) {
    (
        hashify::map_ignore_case!(key, u8, "first" => 1, "second" => 2),
        hashify::set_ignore_case!(key, "first", "second"),
        hashify::fnc_map_ignore_case!(key, "first" => 1, _ => default),
    )
}
