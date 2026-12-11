use dot_parser::{ast::Graph, canonical};
use dot_parser_macros::{from_dot_file, from_dot_string};

pub fn file_graph() -> Graph<(&'static str, &'static str)> {
    from_dot_file!("sample.dot")
}

pub fn inline_graph() -> Graph<(&'static str, &'static str)> {
    from_dot_string!("digraph { A -> B [label = test]; }")
}

pub fn canonical_graph() -> canonical::Graph<(&'static str, &'static str)> {
    canonical::Graph::from(inline_graph())
}
