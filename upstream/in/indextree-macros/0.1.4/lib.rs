use indextree::{Arena, NodeId, macros::tree};

pub fn populate(arena: &mut Arena<&'static str>) -> NodeId {
    let existing = arena.new_node("root");
    tree!(arena, existing => { "child" => { "grandchild" }, "sibling" })
}

pub fn new_root(arena: &mut Arena<&'static str>) -> NodeId {
    tree!(arena, "root")
}
