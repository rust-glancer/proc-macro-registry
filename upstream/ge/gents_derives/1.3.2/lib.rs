use gents_derives::{gents_header, ts_interface, Interface, TS};

#[derive(TS)]
#[ts(file_name = "record.ts")]
pub struct Record {
    pub title: String,
}

#[derive(Interface)]
#[ts(file_name = "api.ts")]
pub struct Api {
    pub count: fn(id: Option<u32>) -> String,
    pub name: fn() -> String,
}

pub struct Worker;

#[ts_interface(file_name = "worker.ts", ident = "Task")]
impl Worker {
    pub fn run() {}
}

#[cfg(not(test))]
#[gents_header(file_name = "view.ts")]
pub struct View {
    pub count: u32,
}
