use getset2::Getset2;

#[derive(Getset2)]
#[getset2(get_ref, set_with)]
pub struct Record {
    #[getset2(get_copy(pub, const), set(pub = "crate"))]
    code: u32,
    #[getset2(set, get_mut, skip(set_with))]
    name: String,
}

pub fn update(mut record: Record) -> Record {
    *record.name_mut() = String::from("new");
    record.set_code(record.code() + 1);
    record
}
