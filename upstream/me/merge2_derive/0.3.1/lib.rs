use merge2::Merge;

#[derive(Merge)]
pub struct Config {
    pub label: Option<String>,
    #[merge(strategy = keep_larger)]
    pub revision: u32,
    #[merge(skip)]
    pub identifier: String,
}

fn keep_larger(left: &mut u32, right: &mut u32) {
    *left = (*left).max(*right);
}

#[derive(Merge)]
pub struct Revision(#[merge(strategy = keep_larger)] pub u32);
