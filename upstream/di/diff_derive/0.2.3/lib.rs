use diff::Diff;

#[derive(Diff)]
#[diff(name(Change))]
pub struct Item {
    #[diff(name(new_count))]
    pub count: u32,
}

pub fn change(previous: &Item, next: &Item) -> Change {
    previous.diff(next)
}

#[derive(Diff)]
#[diff(name(EntryDelta))]
pub struct Entry(pub u16, bool);

pub fn entry_delta(previous: &Entry, next: &Entry) -> EntryDelta {
    previous.diff(next)
}
