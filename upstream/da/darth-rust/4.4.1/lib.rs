#[derive(darth_rust::DarthRust, serde::Serialize, serde::Deserialize)]
pub struct Record {
    pub value: u32,
}

pub fn synchronized(value: u32) -> std::sync::Arc<std::sync::Mutex<Record>> {
    Record { value }.to_arc_mutex()
}
