use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, LinkedList};

pub fn collect() {
    let _: Vec<u8> = velcro::vec![1, ..(2..4), 4];
    let _: Vec<u16> = velcro::vec_from![1u8, ..(2u8..4)];
    let _: Vec<u16> = velcro::vec_from![..(2u8..4); 1];
    let _: HashSet<u8> = velcro::hash_set![1, ..(2..4)];
    let _: HashSet<u16> = velcro::hash_set_from![1u8, ..(2u8..4)];
    let _: BTreeSet<u8> = velcro::btree_set![1, ..(2..4)];
    let _: BTreeSet<u16> = velcro::btree_set_from![1u8, ..(2u8..4)];
    let _: LinkedList<u8> = velcro::linked_list![1, ..(2..4)];
    let _: LinkedList<u16> = velcro::linked_list_from![1u8, ..(2u8..4)];
    let _: HashMap<String, u8> = velcro::hash_map![String::from("foo"): 1];
    let _: HashMap<u16, u16> = velcro::hash_map_from![..(1u8..3): 4u8];
    let _: BTreeMap<u8, u8> = velcro::btree_map![1: 2, ..(3..5): 6];
    let _: BTreeMap<u16, u16> = velcro::btree_map_from![..(1u8..3): 4u8];
    let _: Vec<u8> = velcro::iter![1, ..(2..4)].collect();
    let _: Vec<u16> = velcro::iter_from![1u8, ..(2u8..4)].collect();
    let _: Vec<(u8, u8)> = velcro::map_iter![1: 2, ..(3..5): 6].collect();
    let _: Vec<(u16, u16)> = velcro::map_iter_from![..(1u8..3): 4u8].collect();
}
