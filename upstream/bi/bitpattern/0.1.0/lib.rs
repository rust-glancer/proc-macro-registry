pub fn parts(flags: u8) -> Option<(u8, u8)> {
    bitpattern::bitpattern!("1aa0_aa00", flags)
}
