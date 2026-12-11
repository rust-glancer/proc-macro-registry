use derive_generic_visitor::{
    visitable_group, Drive, DriveMut, DriveTwo, Visit, VisitMut, VisitTwo, Visitor,
};

#[derive(Drive, DriveMut, DriveTwo)]
pub struct Node {
    pub name: String,
    #[drive(skip)]
    pub cached: bool,
}

#[derive(Visitor, Visit, VisitMut)]
#[visit(skip(String), drive(Node))]
pub struct Walker;

#[derive(VisitTwo)]
#[visit_two(skip(String), drive(Node))]
pub struct Compare;

impl derive_generic_visitor::Visitor for Compare {
    type Break = ();
}

#[visitable_group(visitor(drive(&GroupWalker), infallible), skip(String))]
pub trait Visitable {}

pub struct Group;
impl GroupWalker for Group {}
