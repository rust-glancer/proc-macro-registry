use gdnative::prelude::*;
use gdnative_export_node_as_path::extends;

#[extends(Node)]
pub struct Scene {
    #[export_path]
    child: Option<Ref<Node>>,
    #[export_path]
    children: Vec<Ref<Node>>,
}

#[methods]
impl Scene {
    #[method]
    fn _ready(&mut self, #[base] owner: &Node) {
        self.grab_nodes_by_path(owner);
    }
}
