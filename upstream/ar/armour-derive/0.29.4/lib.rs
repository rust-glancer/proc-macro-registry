use armour_typ::{GetRefs as _, GetType as _, IdLeaf, KeyShape};
use metrics::{counter, histogram};

#[derive(armour_derive::GetType, armour_derive::GetRefs)]
#[get_type(rename = "ArchiveRecord")]
struct Record {
    count: u32,
}

struct Leaf(u64);

impl IdLeaf for Leaf {
    const BRAND: &'static str = "archive";

    fn id(&self) -> Option<u64> {
        Some(self.0)
    }
}

impl KeyShape for Leaf {
    const SHAPE: &'static [&'static str] = &["archive"];

    fn from_ids(ids: &[u64]) -> Option<Self> {
        ids.first().copied().map(Self)
    }
}

#[derive(armour_derive::KeyShape)]
struct ArchiveKey {
    leaf: Leaf,
}

#[armour_derive::armour_metrics(prefix = "archive", name = label)]
pub fn verify(label: &'static str) {
    let _ = Record::TYPE;
    let _ = Record::refs();
    let Some(key) = ArchiveKey::from_ids(&[1]) else {
        return;
    };
    assert_eq!(key.leaf.id(), Some(1));
}
