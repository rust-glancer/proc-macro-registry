pub struct Leaf {
    pub count: u8,
}

pub struct Root {
    pub leaf: Leaf,
}

swc_visit_macros::define!({
    pub struct Leaf {
        pub count: u8,
    }

    pub struct Root {
        pub leaf: Leaf,
    }
});

struct Counter(u8);

impl Visit for Counter {
    fn visit_leaf(&mut self, leaf: &Leaf) {
        self.0 += leaf.count;
    }
}

pub fn count(root: &Root) -> u8 {
    let mut visitor = Counter(0);
    root.visit_with(&mut visitor);
    visitor.0
}

pub fn fold<V: Fold>(root: Root, visitor: &mut V) -> Root {
    root.fold_with(visitor)
}
