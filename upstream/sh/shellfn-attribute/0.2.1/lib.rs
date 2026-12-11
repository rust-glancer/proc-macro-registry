use shellfn::shell;

#[shell(no_panic)]
pub fn noop() {
    "true"
}

#[shell]
pub fn count() -> Result<u32, Box<dyn std::error::Error>> {
    "printf 7"
}

#[shell]
pub fn counts() -> Vec<u32> {
    "printf '1\\n2\\n'"
}

#[shell(cmd = "sh -c")]
pub fn sh_count() -> u32 {
    "printf 7"
}
