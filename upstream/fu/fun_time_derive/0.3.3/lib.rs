use fun_time::fun_time;

#[fun_time(give_back)]
pub fn count(entries: &[u32]) -> usize {
    entries.len()
}

#[fun_time(give_back = true)]
pub fn update(out: &mut bool) -> () {
    *out = true;
}

pub fn returns_duration() -> (usize, std::time::Duration) {
    count(&[])
}

#[fun_time_derive::fun_time]
pub fn current(port: u16) -> u16 {
    port
}
