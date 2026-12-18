xflags::xflags! {
    cmd app {
        required input: String
        optional --verbose
        repeated --debug
    }
}

pub fn parse(args: Vec<std::ffi::OsString>) -> xflags::Result<App> {
    App::from_vec(args)
}

pub fn main_arguments() -> (String, bool) {
    let flags = xflags::parse_or_exit! {
        required input: String
        optional --verbose
    };
    (flags.input, flags.verbose)
}
