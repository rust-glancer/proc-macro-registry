#[derive(is_tree::IsTree)]
pub struct Node {
    #[tree(path_segment)]
    pub name: String,
}

#[derive(is_tree::IsTree)]
pub struct Folder {
    #[tree(path_segment)]
    pub name: String,
    #[tree(branch)]
    pub nodes: Vec<Node>,
}
