use derive_dynamic_node::{DynamicNode, GraplStaticId};
use grapl_graph_descriptions::graph_description::{DynamicNode, IdStrategy, Node, Static};

#[derive(DynamicNode, GraplStaticId)]
pub struct Service {
    #[grapl]
    pub name: String,
    pub address: String,
}

pub fn witness(seen_at: u64) -> Node {
    ServiceNode::new(ServiceNode::static_strategy(), seen_at).into()
}
