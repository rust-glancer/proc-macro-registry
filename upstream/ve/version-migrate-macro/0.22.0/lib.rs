use serde::Serialize;
use version_migrate::FromDomain;
use version_migrate_macro::{Queryable, VersionMigrate, Versioned};

#[derive(Serialize, Versioned)]
#[versioned(
    version = "1.2.0",
    data_key = "payload",
    queryable = true,
    queryable_key = "tasks"
)]
pub struct TaskV2 {
    pub name: String,
}

#[derive(Queryable, VersionMigrate)]
#[queryable(entity = "tasks")]
#[version_migrate(entity = "tasks", latest = TaskV2, save = true)]
pub struct Task {
    pub name: String,
}

impl FromDomain<Task> for TaskV2 {
    fn from_domain(task: Task) -> Self {
        Self { name: task.name }
    }
}
