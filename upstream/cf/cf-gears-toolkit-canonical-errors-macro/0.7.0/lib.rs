use toolkit_canonical_errors::builder::{NoContext, ResourceMissing};
use toolkit_canonical_errors::{ResourceErrorBuilder, resource_error};

#[resource_error(gts_id!("cf.core.users.user.v1~"))]
pub struct UserError;

pub fn record_missing() -> ResourceErrorBuilder<ResourceMissing, NoContext> {
    UserError::not_found("missing user")
}
