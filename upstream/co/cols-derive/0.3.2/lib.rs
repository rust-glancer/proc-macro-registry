use cols::Cols;

#[derive(Cols)]
pub struct Process {
    #[column(header = "PID", right, width_fixed = 8, json_type = "Number")]
    pub id: u32,
    pub label: Option<String>,
    #[column(children)]
    pub children: Vec<Process>,
}

pub fn render(processes: &[Process]) -> cols::Table {
    Process::to_table_with(processes, &[ProcessHeader::Id, ProcessHeader::Label])
}
