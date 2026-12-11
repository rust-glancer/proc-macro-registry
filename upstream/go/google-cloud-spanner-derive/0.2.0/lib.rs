use google_cloud_spanner::statement::{ToStruct, Types};
use google_cloud_spanner_derive::{Query, Table};
use time::OffsetDateTime;

#[derive(Table)]
pub struct Actor {
    #[spanner(name = "ActorId")]
    pub id: i64,
    #[spanner(commitTimestamp)]
    pub updated_at: OffsetDateTime,
}

#[derive(Query)]
pub struct SearchResult {
    pub user_id: String,
    #[spanner(name = "Actors")]
    pub entries: Vec<Actor>,
}

pub fn columns() -> Types {
    Actor::get_types()
}
