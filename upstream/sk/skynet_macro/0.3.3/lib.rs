use skynet_api::{
    HyUuid,
    entity::notifications::{self, Column},
    hyuuid::uuids2strings,
    request::{Condition, PaginationParam, TimeParam},
    sea_orm::{self, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter},
};
use skynet_macro::{common_req, default_viewer};

#[common_req(Column)]
pub struct Query {
    page: PaginationParam,
    time: TimeParam,
}

pub struct NotificationViewer;

#[default_viewer(notifications)]
impl NotificationViewer {}

pub async fn find<C: sea_orm::ConnectionTrait>(
    db: &C,
    query: Query,
) -> anyhow::Result<(Vec<notifications::Model>, u64)> {
    NotificationViewer::find(db, query.common_cond()).await
}
