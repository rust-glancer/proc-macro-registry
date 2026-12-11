use serde::{Deserialize, Serialize};
use treeflection::{Node, NodeRunner, NodeToken};
use treeflection_derive::Node;

#[derive(Clone, Default, Deserialize, Node, Serialize)]
#[NodeActions(NodeAction(function = "show", return_string))]
pub struct Child {
    pub label: String,
}

impl Child {
    fn show(&self) -> String {
        self.label.clone()
    }
}

#[derive(Clone, Default, Deserialize, Node, Serialize)]
pub enum Entry {
    #[default]
    Empty,
    Label {
        value: String,
    },
    Pair(u32, u32),
}

pub fn render(node: &mut impl Node, runner: NodeRunner) -> String {
    node.node_step(runner)
}
