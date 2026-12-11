mod tokio_event_adapter_runtime {
    pub fn publish_event(_name: &str, _bytes: Vec<u8>) {}
}

#[derive(serde::Serialize)]
pub struct Report {
    pub code: u8,
}

pub fn publish(report: Report) {
    nanoservices_utils::publish_event!(report);
}
