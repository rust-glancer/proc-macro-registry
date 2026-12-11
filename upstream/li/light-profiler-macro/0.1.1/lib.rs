use light_program_profiler::profile;

#[profile]
pub fn checked(count: u32) -> Option<u32> {
    if count == 0 {
        return None;
    }
    Some(count)
}
