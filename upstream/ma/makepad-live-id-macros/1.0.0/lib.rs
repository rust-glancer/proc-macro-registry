use makepad_live_id::{FromLiveId, LiveId, id, id_lut, ids, live_id, live_id_num, some_id};

#[derive(FromLiveId)]
pub struct Style(pub LiveId);

pub const ROOT: LiveId = live_id!(root);
pub const OPTIONAL: Option<LiveId> = some_id!(root);
pub const PATH: &[LiveId] = id!(root.item);
pub const PATHS: &[&[LiveId]] = ids!(root.item, other.path);
pub const NUMBERED: LiveId = live_id_num!(root, 7);

pub fn interned() -> LiveId {
    id_lut!(root)
}
