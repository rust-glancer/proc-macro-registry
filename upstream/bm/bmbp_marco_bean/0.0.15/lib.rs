use serde::{Deserialize, Serialize};

#[bmbp_marco_bean::bean]
struct Plain {
    title: String,
}

#[bmbp_marco_bean::tree_bean_option(org)]
struct Tree {
    title: String,
}

#[bmbp_marco_bean::rdbc_tree_bean_option(org)]
struct DatabaseEntry {
    title: String,
}

pub fn verify() {
    let mut plain = Plain::new();
    let _ = plain.set_title(String::from("plain")).get_title();

    let mut tree = Tree::new();
    let _ = tree.set_org_order(Some(1)).get_org_children();

    let mut row = DatabaseEntry::new();
    let _ = row.set_data_sort(Some(1)).get_org_name();
}
