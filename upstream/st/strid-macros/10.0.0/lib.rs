use strid::{braid, braid_ref};

#[braid(ref_name = "ItemId")]
pub struct ItemIdBuf;

#[braid_ref]
pub struct Label(str);
