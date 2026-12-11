use namespaced_id::{
    IdComponentRef, NamespacedIdRef, OperationIdRef, ident, ident_component, op_ident,
};

pub const COMPONENT: &IdComponentRef = ident_component!("reports");
pub const ID: &NamespacedIdRef = ident!("reports:pending");
pub const OPERATION: &OperationIdRef = op_ident!("reports:pending:open");
