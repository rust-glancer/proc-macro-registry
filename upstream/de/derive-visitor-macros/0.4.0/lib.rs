#[derive(derive_visitor::Drive, derive_visitor::DriveMut)]
pub struct Leaf;

#[derive(derive_visitor::Drive, derive_visitor::DriveMut)]
pub struct Branch {
    pub leaf: Leaf,
    #[drive(skip)]
    pub identifier: u32,
}

#[derive(derive_visitor::Visitor)]
#[visitor(Leaf(enter = "process_leaf"))]
pub struct ReadVisitor;

impl ReadVisitor {
    fn process_leaf(&mut self, _: &Leaf) {}
}

#[derive(derive_visitor::VisitorMut)]
#[visitor(Leaf(enter = "process_leaf"))]
pub struct WriteVisitor;

impl WriteVisitor {
    fn process_leaf(&mut self, _: &mut Leaf) {}
}
