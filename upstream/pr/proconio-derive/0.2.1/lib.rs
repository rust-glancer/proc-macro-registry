use proconio::{derive_readable, fastout, marker::Usize1};

#[derive_readable]
pub struct Edge {
    pub to: Usize1,
    pub weight: u32,
}

#[derive_readable]
pub struct Index(pub Usize1);

#[derive_readable]
pub struct Ignored;

pub fn destination(edge: Edge) -> usize {
    edge.to
}

#[fastout]
pub fn show(index: usize) {
    println!("{index}");
}
