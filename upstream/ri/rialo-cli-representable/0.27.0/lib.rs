use rialo_cli_representable::Representable;
use rialo_cli_representation::HumanReadable;
use serde::Serialize;

#[derive(Representable, Serialize)]
pub struct Record {
    pub id: u64,
}

#[derive(Representable, Serialize)]
#[representable(human_readable = "render_status")]
pub struct Status {
    pub active: bool,
}

fn render_status(status: &Status) -> String {
    format!("Active: {}", status.active)
}

pub fn example() -> (String, String) {
    (
        Record { id: 1 }.human_readable(),
        Status { active: true }.human_readable(),
    )
}
