use taskee::{Task, TaskHandle, TaskStatus};

#[derive(Default, Debug, Clone, PartialEq, TaskStatus)]
pub enum Status {
    #[default]
    Pending,
    #[terminal]
    Finished(u32),
}

#[derive(Default, Clone, Task)]
#[taskee(status, progress)]
pub struct Export {
    status: Status,
    current: u64,
    total: u64,
    progress: u8,
}

pub fn task() -> (ExportTask, TaskHandle<Export>) {
    ExportTask::new("export")
}
