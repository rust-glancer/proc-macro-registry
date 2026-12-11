use merged::Merge;

fn keep_larger(left: &mut u32, right: u32) {
    *left = (*left).max(right);
}

#[derive(Merge)]
#[merge(strategy = keep_larger)]
pub struct Settings {
    pub retries: u32,
    #[merge(strategy = merged::option::overwrite_none)]
    pub port: Option<u16>,
    #[merge(skip)]
    pub name: String,
}

pub fn combine(mut left: Settings, right: Settings) -> Settings {
    left.merge(right);
    left
}

#[derive(Merge)]
pub struct Revision(#[merge(strategy = keep_larger)] pub u32);
