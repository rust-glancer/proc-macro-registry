use relational_types::{GetCorresponding, IdxSet, OneToMany};
use typed_index_collection::Idx;

pub struct Parent;
pub struct Child;

#[derive(GetCorresponding)]
pub struct Model {
    #[get_corresponding(weight = "1")]
    pub parent_to_child: OneToMany<Parent, Child>,
}
