use revision::{SerializeRevisioned, revisioned};

#[revisioned(revision = 1)]
pub struct Record {
    pub value: u32,
}

pub fn encode(value: u32) -> Result<(u16, Vec<u8>), revision::Error> {
    let mut bytes = Vec::new();
    Record { value }.serialize_revisioned(&mut bytes)?;
    Ok((Record::REVISION, bytes))
}

#[revisioned(revision = 1, serialize = false)]
pub struct ReadOnly {
    pub value: u32,
}

pub fn skip_read_only(reader: &mut impl std::io::Read) -> Result<(), revision::Error> {
    <ReadOnly as revision::SkipRevisioned>::skip_revisioned(reader)
}
