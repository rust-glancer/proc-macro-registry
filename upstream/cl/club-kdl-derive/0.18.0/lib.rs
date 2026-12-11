use club_kdl::{KdlDeserialize, KdlSerialize};

#[derive(KdlSerialize, KdlDeserialize)]
#[kdl(name = "task", alias = "job")]
pub struct Task {
    #[kdl(property(rename = "is-active"))]
    pub active: bool,
    pub comment: Option<String>,
}

pub fn serialize(task: &Task) -> club_kdl::Result<club_kdl::ast::Node<'_>> {
    task.to_kdl_node()
}
