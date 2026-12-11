use key_paths_derive::{Akp, Cp, Kp, Pkp};

#[derive(Default, Kp, Akp, Pkp, Cp)]
pub struct Record {
    pub index: u32,
    pub name: Option<String>,
}

#[derive(Kp)]
pub struct BoxedCount {
    pub count: Box<u32>,
}

pub fn boxed_count_key_path() {
    let _ = BoxedCount::count();
}
