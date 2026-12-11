pub struct ProtoRecord {
    pub title: String,
}

#[derive(derive_pb::Pb)]
#[pb(pb_name = "ProtoRecord")]
pub struct Record {
    pub title: String,
}

pub fn copied(proto: ProtoRecord) -> ProtoRecord {
    Record::from(proto).into()
}
