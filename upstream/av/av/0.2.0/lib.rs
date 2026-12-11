use av::{author, cite, panics, safety, ver, verlog};

#[author(name = "Alex")]
#[cite(work = "The Manual")]
#[panics(never)]
#[ver(deprecated, since = "1.0", note = "use new")]
#[verlog(stable, since = "0.9")]
pub fn old() -> u32 {
    1
}

#[safety("The caller must ensure the pointer is valid.")]
pub unsafe fn reads(pointer: *const u32) -> u32 {
    unsafe { *pointer }
}
