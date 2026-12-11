//! Typed registration metadata from the public macros, without a database connection.

use autumn_harvest::{ActivityContext, DagBuilder, WebhookCtx, WorkflowContext, WorkflowId};

#[autumn_harvest::workflow(execution_timeout = "5m")]
pub async fn order_flow(_ctx: &WorkflowContext, order: String) -> Result<String, String> {
    Ok(order)
}

#[autumn_harvest::activity(start_to_close = "30s")]
pub async fn pack(_ctx: &ActivityContext) -> Result<(), String> {
    Ok(())
}

#[autumn_harvest::dag]
pub fn pipeline(dag: &mut DagBuilder) {
    let _pack = dag.activity(pack);
}

#[autumn_harvest::query(workflow = "order_flow")]
pub fn status(_ctx: &WorkflowContext) -> Result<bool, String> {
    Ok(true)
}

#[autumn_harvest::update(workflow = "order_flow")]
pub async fn update_order(_ctx: &WorkflowContext, id: String) -> Result<String, String> {
    Ok(id)
}

#[autumn_harvest::signal(workflow = "order_flow")]
pub fn cancel(_ctx: &WorkflowContext, _reason: String) {}

#[autumn_harvest::webhook(path = "/orders", starts = "order_flow")]
pub fn map_order(_ctx: &WebhookCtx, id: String) -> Result<WorkflowId, String> {
    Ok(WorkflowId::new(id))
}

#[test]
fn registration_lists_use_the_annotated_functions() {
    assert_eq!(autumn_harvest::workflows![order_flow][0].name, "order_flow");
    assert_eq!(autumn_harvest::activities![pack][0].name, "pack");
    assert_eq!(autumn_harvest::dags![pipeline][0].name, "pipeline");
    assert_eq!(autumn_harvest::queries![status][0].name, "status");
    assert_eq!(
        autumn_harvest::updates![update_order][0].name,
        "update_order"
    );
    assert_eq!(autumn_harvest::signals![cancel][0].name, "cancel");
    assert_eq!(autumn_harvest::webhooks![map_order][0].path, "/orders");
}
